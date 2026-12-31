use std::net::TcpListener;
use std::process::ExitCode;

#[cfg(not(target_family = "wasm"))]
use crate::PageResponse;
use crate::Server;

#[cfg(not(target_family = "wasm"))]
pub async fn serve_on(server: &Server, listener: TcpListener) -> ExitCode {
    use crate::GameEvent;
    use crate::web::constants::{EVENT_CAPACITY, MAX_CONNECTIONS, MAX_MESSAGE_BYTES};
    use axum::Router;
    use axum::extract::ws::WebSocketUpgrade;
    use axum::extract::{Path, State};
    use axum::http::{HeaderMap, StatusCode};
    use axum::response::IntoResponse;
    use axum::routing::get;
    use std::sync::atomic::Ordering;
    if listener.set_nonblocking(true).is_err() {
        eprintln!("verdigris-server: could not listen on the given socket");
        return ExitCode::FAILURE;
    }
    let Ok(listener) = tokio::net::TcpListener::from_std(listener) else {
        eprintln!("verdigris-server: could not listen on the given socket");
        return ExitCode::FAILURE;
    };
    let (events_tx, mut events_rx) = tokio::sync::mpsc::channel::<GameEvent>(EVENT_CAPACITY);
    server.set_events_sender(Some(events_tx));
    let dispatcher = server.clone();
    tokio::spawn(async move {
        while let Some(event) = events_rx.recv().await {
            dispatcher.handle_game_event(event);
        }
    });
    server.spawn_idle_cleanup();
    let page = |shared: &Server, file: &str, headers: &HeaderMap| {
        let gzip = headers
            .get("accept-encoding")
            .is_some_and(|value| value.to_str().unwrap_or_default().contains("gzip"));
        let etag = headers.get("if-none-match").and_then(|v| v.to_str().ok()).map(str::to_owned);
        Server::respond_to(shared.page_file(file, gzip, etag.as_deref()))
    };
    let index_handler = move |State(shared): State<Server>, headers: HeaderMap| async move {
        page(&shared, "index.html", &headers)
    };
    let file_handler = move |State(shared): State<Server>,
                             Path(file): Path<String>,
                             headers: HeaderMap| async move {
        page(&shared, &file, &headers)
    };
    let by_name = |pick: fn(&Server, &str) -> PageResponse| {
        move |State(shared): State<Server>, Path(name): Path<String>| async move {
            Server::respond_to(pick(&shared, &name))
        }
    };
    let by_game_name = |pick: fn(&Server, &str) -> PageResponse| {
        move |State(shared): State<Server>, Path((_code, name)): Path<(String, String)>| async move {
            Server::respond_to(pick(&shared, &name))
        }
    };
    let socket_handler = |upgrade: WebSocketUpgrade, State(shared): State<Server>| async move {
        if shared.connections.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        shared.connections.fetch_add(1, Ordering::SeqCst);
        upgrade.max_message_size(MAX_MESSAGE_BYTES).on_upgrade(move |socket| async move {
            shared.handle_socket(socket).await;
            shared.connections.fetch_sub(1, Ordering::SeqCst);
        })
    };
    let secret = server.secret.clone();
    let cards = format!("/{secret}/cards");
    let by_card_name = format!("{cards}/by-name/{{name}}");
    let game_by_name = format!("/{secret}/game/{{code}}/cards/by-name/{{name}}");
    let router = Router::new()
        .route(&format!("/{secret}"), get(index_handler))
        .route(&format!("/{secret}/"), get(index_handler))
        .route(&format!("/{secret}/game/{{code}}"), get(index_handler))
        .route(&format!("/{secret}/socket"), get(socket_handler))
        .route(
            &format!("{cards}/{{file}}"),
            get(by_name(Server::card_file)),
        )
        .route(&by_card_name, get(by_name(Server::card_picture)))
        .route(
            &format!("{by_card_name}/printed"),
            get(by_name(Server::printed_card)),
        )
        .route(&game_by_name, get(by_game_name(Server::card_picture)))
        .route(
            &format!("{game_by_name}/printed"),
            get(by_game_name(Server::printed_card)),
        )
        .route(&format!("/{secret}/{{file}}"), get(file_handler))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .with_state(server.clone());
    let shutdown_server = server.clone();
    let graceful = async move { shutdown_server.wait_for_shutdown().await };
    let result = axum::serve(listener, router).with_graceful_shutdown(graceful).await;
    server.set_events_sender(None);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("verdigris-server: serving ended with an error: {error}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(target_family = "wasm")]
pub async fn serve_on(_server: &Server, _listener: TcpListener) -> ExitCode {
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {

    use futures::{SinkExt, StreamExt};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio_tungstenite::tungstenite::Message;

    use crate::{
        ClientMessage, GameEvent, GameEventKind, MoveKind, Server, ServerMessage, make_game,
        receive_message, receive_view_message, send_client, start_test_server,
    };

    #[tokio::test]
    async fn test_usage() {
        let dir = std::env::temp_dir().join("verdigris-server-serve-test-main");
        let _cleaned = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temp page dir");
        std::fs::write(dir.join("index.html"), "<html>verdigris page</html>").expect("index");
        let secret = "testsecret1234567890abcd".to_owned();
        let server = Server::from_parts(secret.clone(), dir, std::path::PathBuf::from("cards"));
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("binding");
        let address = listener.local_addr().expect("the address");
        let serving = server.clone();
        let handle = tokio::spawn(async move { serving.serve_on(listener).await });
        let fetch = |path: String| async move {
            let mut stream = tokio::net::TcpStream::connect(address).await.expect("connecting");
            let request =
                format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
            stream.write_all(request.as_bytes()).await.expect("writing the request");
            let mut response = String::new();
            stream.read_to_string(&mut response).await.expect("reading the response");
            response
        };
        let wrong = fetch("/wrongsecret/".to_owned()).await;
        assert!(wrong.starts_with("HTTP/1.1 404"), "wrong secret: {wrong}");
        assert_eq!(wrong.split("\r\n\r\n").nth(1), Some(""));
        let page = fetch(format!("/{secret}/")).await;
        assert!(page.starts_with("HTTP/1.1 200"), "the page: {page}");
        assert!(page.contains("verdigris page"));
        let (code, _token, mut first, mut second) = make_game!(address, format!("{secret}/socket"));
        let view_first = receive_view_message!(first).expect("first view");
        let view_second = receive_view_message!(second).expect("second view");
        assert!(
            view_first
                .players
                .iter()
                .find(|player| player.seat == 0)
                .is_some_and(|player| player.hand.iter().any(|card| card.name.is_some()))
        );
        assert!(
            view_first
                .players
                .iter()
                .find(|player| player.seat == 1)
                .is_some_and(|player| player.hand.iter().all(|card| card.name.is_none()))
        );
        assert!(
            view_second
                .players
                .iter()
                .find(|player| player.seat == 1)
                .is_some_and(|player| player.hand.iter().any(|card| card.name.is_some()))
        );
        assert!(
            view_second
                .players
                .iter()
                .find(|player| player.seat == 0)
                .is_some_and(|player| player.hand.iter().all(|card| card.name.is_none()))
        );
        assert_eq!(code.len(), 4);
        server.request_shutdown();
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
        assert!(matches!(outcome, Ok(Ok(std::process::ExitCode::SUCCESS))));
    }

    #[tokio::test]
    async fn a_move_changes_both_views() {
        let (server, secret, address, handle) =
            start_test_server!("verdigris-server-serve-test-move");
        let (_code, _token, mut first, mut second) =
            make_game!(address, format!("{secret}/socket"));
        let view_first = receive_view_message!(first).expect("first view");
        let view_second = receive_view_message!(second).expect("second view");
        let first_move = view_first
            .moves
            .iter()
            .find(|movement| movement.kind != MoveKind::Concede)
            .map(|movement| (movement.number, view_first.revision));
        let second_move = view_second
            .moves
            .iter()
            .find(|movement| movement.kind != MoveKind::Concede)
            .map(|movement| (movement.number, view_second.revision));
        let (use_first, number, revision) = match (first_move, second_move) {
            (Some((number, revision)), _) => (true, number, revision),
            (None, Some((number, revision))) => (false, number, revision),
            (None, None) => panic!("neither seat has a move"),
        };
        if use_first {
            send_client!(
                first,
                ClientMessage::TakeMoves {
                    revision,
                    moves: vec![number],
                    amounts: Vec::new(),
                }
            );
        } else {
            send_client!(
                second,
                ClientMessage::TakeMoves {
                    revision,
                    moves: vec![number],
                    amounts: Vec::new(),
                }
            );
        }
        let after_first = receive_view_message!(first).expect("view after the move (first)");
        let after_second = receive_view_message!(second).expect("view after the move (second)");
        assert!(after_first != view_first || after_second != view_second);
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }

    #[tokio::test]
    async fn shutdown_tells_the_seats_the_game_closed() {
        let (server, secret, address, handle) =
            start_test_server!("verdigris-server-serve-test-shutdown-closed");
        let (_code, _token, mut first, _second) = make_game!(address, format!("{secret}/socket"));
        let _view = receive_view_message!(first).expect("the first view");
        server.request_shutdown();
        let mut saw_closed = false;
        for _ in 0..20 {
            match receive_message!(first) {
                Some(ServerMessage::Closed { text }) => {
                    assert!(text.contains("stopping"), "closed text: {text}");
                    saw_closed = true;
                    break;
                }
                Some(_) => {}
                None => break,
            }
        }
        assert!(
            saw_closed,
            "the seat receives Closed before the socket ends"
        );
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }

    #[tokio::test]
    async fn reconnect_keeps_the_seat_and_a_third_is_refused() {
        let (server, secret, address, handle) =
            start_test_server!("verdigris-server-serve-test-rejoin");
        let (code, token, first, _second) = make_game!(address, format!("{secret}/socket"));
        drop(first);
        let (mut rejoined, _) =
            tokio_tungstenite::connect_async(format!("ws://{address}/{secret}/socket"))
                .await
                .expect("rejoin socket");
        send_client!(
            rejoined,
            ClientMessage::Rejoin {
                code: code.clone(),
                seat: 0,
                token,
            }
        );
        match receive_message!(rejoined) {
            Some(ServerMessage::Joined { seat, .. }) => assert_eq!(seat, 0),
            other => panic!("expected Joined after rejoin, got {other:?}"),
        }
        assert!(receive_view_message!(rejoined).is_some());
        let (mut third, _) =
            tokio_tungstenite::connect_async(format!("ws://{address}/{secret}/socket"))
                .await
                .expect("third socket");
        send_client!(
            third,
            ClientMessage::JoinGame {
                code: code.clone(),
                deck: None,
            }
        );
        loop {
            match receive_message!(third) {
                Some(ServerMessage::Refused { text }) => {
                    assert!(text.contains("full"), "refusal: {text}");
                    break;
                }
                Some(_) => {}
                None => panic!("third connection was not refused"),
            }
        }
        let garbage = third.send(Message::Binary(vec![0xFF, 0xFF, 0xFF].into())).await;
        assert!(garbage.is_ok());
        let closed = tokio::time::timeout(std::time::Duration::from_secs(5), third.next()).await;
        assert!(!matches!(closed, Ok(Some(Ok(Message::Binary(_))))));
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }

    #[tokio::test]
    async fn reloading_keeps_the_seat_and_the_other_seat_still_reaches_it() {
        let (server, secret, address, handle) =
            start_test_server!("verdigris-server-serve-test-reload");
        let (code, token, mut first_old, mut second) =
            make_game!(address, format!("{secret}/socket"));
        let _view_first = receive_view_message!(first_old).expect("first view");
        let view_second = receive_view_message!(second).expect("second view");
        let (mut rejoined, _) =
            tokio_tungstenite::connect_async(format!("ws://{address}/{secret}/socket"))
                .await
                .expect("rejoin socket");
        send_client!(
            rejoined,
            ClientMessage::Rejoin {
                code: code.clone(),
                seat: 0,
                token,
            }
        );
        match receive_message!(rejoined) {
            Some(ServerMessage::Joined { seat, .. }) => assert_eq!(seat, 0),
            other => panic!("expected Joined after rejoin, got {other:?}"),
        }
        assert!(
            receive_view_message!(rejoined).is_some(),
            "view after rejoin"
        );
        drop(first_old);
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let (number, revision) = view_second
            .moves
            .iter()
            .find(|movement| movement.kind == MoveKind::Concede)
            .map(|movement| (movement.number, view_second.revision))
            .expect("the other seat can concede");
        send_client!(
            second,
            ClientMessage::TakeMoves {
                revision,
                moves: vec![number],
                amounts: Vec::new(),
            }
        );
        assert!(
            receive_view_message!(rejoined).is_some(),
            "a move by the other seat must still reach the rejoined connection"
        );
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }

    #[tokio::test]
    async fn ping_and_pong_do_not_close_the_connection_but_text_does() {
        let (server, secret, address, handle) =
            start_test_server!("verdigris-server-serve-test-ping");
        let (mut client, _) =
            tokio_tungstenite::connect_async(format!("ws://{address}/{secret}/socket"))
                .await
                .expect("socket");
        client.send(Message::Ping(vec![1, 2, 3].into())).await.expect("sending ping");
        send_client!(client, ClientMessage::ListGames);
        match receive_message!(client) {
            Some(ServerMessage::WaitingGames { .. }) => {}
            other => panic!("ping closed the connection or was not answered: {other:?}"),
        }
        client.send(Message::Pong(vec![1, 2, 3].into())).await.expect("sending pong");
        send_client!(client, ClientMessage::ListGames);
        match receive_message!(client) {
            Some(ServerMessage::WaitingGames { .. }) => {}
            other => panic!("pong closed the connection or was not answered: {other:?}"),
        }
        client.send(Message::Text("hello".into())).await.expect("sending text");
        let after_text =
            tokio::time::timeout(std::time::Duration::from_secs(5), client.next()).await;
        assert!(
            !matches!(after_text, Ok(Some(Ok(Message::Binary(_))))),
            "a text frame must still close the connection"
        );
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }

    #[tokio::test]
    async fn a_crashed_game_closes_and_the_other_game_goes_on() {
        let (server, secret, address, handle) =
            start_test_server!("verdigris-server-serve-test-crash");
        let (crashed_code, _token, mut crashed_first, _crashed_second) =
            make_game!(address, format!("{secret}/socket"));
        let (_survivor_code, _survivor_token, _survivor_first, _survivor_second) =
            make_game!(address, format!("{secret}/socket"));
        let sender = server.events.lock().expect("events slot").clone().expect("an events sender");
        let _sent = sender.try_send(GameEvent {
            code: crashed_code.clone(),
            kind: GameEventKind::Crashed {
                text: "The game crashed. Start a new game from the home page.".to_owned(),
            },
        });
        loop {
            match receive_message!(crashed_first) {
                Some(ServerMessage::Closed { text }) => {
                    assert!(text.contains("crashed"), "closed text: {text}");
                    break;
                }
                Some(_) => {}
                None => panic!("the crashed game never closed"),
            }
        }
        assert!(server.lobby.waiting_games().iter().all(|game| game.code != crashed_code));
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }
    #[tokio::test]
    async fn card_pictures_download_once_and_then_are_served() {
        use std::sync::{Arc, Mutex};

        use crate::card_images;
        use crate::{CardImageDownloader, FetchedCardImage, PrintedCard};

        fn bears_printed() -> PrintedCard {
            PrintedCard {
                oracle_text: String::new(),
                flavor_text: None,
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }
        }
        let page_dir = tempfile::tempdir().unwrap();
        std::fs::write(
            page_dir.path().join("index.html"),
            "<html>verdigris page</html>",
        )
        .expect("index");
        let cards_dir = tempfile::tempdir().unwrap();
        let downloads = Arc::new(Mutex::new(Vec::<String>::new()));
        let recorded = Arc::clone(&downloads);
        let source: Arc<dyn card_images::traits::image_source::ImageSource> =
            Arc::new(move |name: &str| {
                recorded.lock().unwrap().push(name.to_owned());
                Ok(FetchedCardImage {
                    id: "bears-id".to_owned(),
                    artist: Some("D. J. Cleland-Hura".to_owned()),
                    printed: Some(bears_printed()),
                    art_crop: b"jpeg bytes".to_vec(),
                })
            });
        let downloader = Arc::new(CardImageDownloader::new(
            cards_dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        ));
        let secret = "testsecret1234567890abcd".to_owned();
        let server = Server::from_parts_with_card_images(
            secret.clone(),
            page_dir.path().to_path_buf(),
            cards_dir.path().to_path_buf(),
            downloader,
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("binding");
        let address = listener.local_addr().expect("the address");
        let serving = server.clone();
        let handle = tokio::spawn(async move { serving.serve_on(listener).await });
        let fetch = |path: String| async move {
            let mut stream = tokio::net::TcpStream::connect(address).await.expect("connecting");
            let request =
                format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
            stream.write_all(request.as_bytes()).await.expect("writing the request");
            let mut response = String::new();
            stream.read_to_string(&mut response).await.expect("reading the response");
            response
        };
        let first = fetch(format!("/{secret}/cards/by-name/Grizzly%20Bears")).await;
        assert!(first.starts_with("HTTP/1.1 202"), "missing card: {first}");
        let mut picture_response = String::new();
        for _attempt in 0..100 {
            picture_response = fetch(format!("/{secret}/cards/by-name/Grizzly%20Bears")).await;
            if picture_response.starts_with("HTTP/1.1 200") {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(
            picture_response.starts_with("HTTP/1.1 200"),
            "downloaded: {picture_response}"
        );
        assert!(picture_response.contains("jpeg bytes"));
        let game_relative =
            fetch(format!("/{secret}/game/TEST/cards/by-name/Grizzly%20Bears")).await;
        assert!(
            game_relative.starts_with("HTTP/1.1 200"),
            "game route: {game_relative}"
        );
        let printed = fetch(format!("/{secret}/cards/by-name/Grizzly%20Bears/printed")).await;
        assert!(
            printed.starts_with("HTTP/1.1 200"),
            "printed card: {printed}"
        );
        assert!(printed.contains("10e"));
        assert_eq!(
            downloads
                .lock()
                .unwrap()
                .iter()
                .filter(|name| name.as_str() == "Grizzly Bears")
                .count(),
            1
        );
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }

    #[tokio::test]
    async fn a_desktop_written_card_file_is_served_without_a_download() {
        use std::sync::{Arc, Mutex};

        use crate::card_images;
        use crate::{CardImageDownloader, CardImageManifest, FetchedCardImage, PrintedCard};

        fn bears_printed() -> PrintedCard {
            PrintedCard {
                oracle_text: String::new(),
                flavor_text: None,
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }
        }
        let page_dir = tempfile::tempdir().unwrap();
        std::fs::write(
            page_dir.path().join("index.html"),
            "<html>verdigris page</html>",
        )
        .expect("index");
        let cards_dir = tempfile::tempdir().unwrap();
        let forest_dir = cards_dir.path().join("forest-id");
        std::fs::create_dir_all(&forest_dir).expect("a forest image dir");
        std::fs::write(forest_dir.join("art_crop.jpg"), b"forest jpeg").expect("forest art");
        let mut saved = CardImageManifest::default();
        saved.record_fetch(
            "Forest",
            &FetchedCardImage {
                id: "forest-id".to_owned(),
                artist: None,
                printed: Some(bears_printed()),
                art_crop: Vec::new(),
            },
            0,
        );
        saved.save(cards_dir.path());
        let downloads = Arc::new(Mutex::new(Vec::<String>::new()));
        let recorded = Arc::clone(&downloads);
        let source: Arc<dyn card_images::traits::image_source::ImageSource> =
            Arc::new(move |name: &str| {
                recorded.lock().unwrap().push(name.to_owned());
                Err(card_images::ImageFetchError::Unavailable)
            });
        let downloader = Arc::new(CardImageDownloader::new(
            cards_dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        ));
        let secret = "testsecret1234567890abcd".to_owned();
        let server = Server::from_parts_with_card_images(
            secret.clone(),
            page_dir.path().to_path_buf(),
            cards_dir.path().to_path_buf(),
            downloader,
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("binding");
        let address = listener.local_addr().expect("the address");
        let serving = server.clone();
        let handle = tokio::spawn(async move { serving.serve_on(listener).await });
        let fetch = |path: String| async move {
            let mut stream = tokio::net::TcpStream::connect(address).await.expect("connecting");
            let request =
                format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
            stream.write_all(request.as_bytes()).await.expect("writing the request");
            let mut response = String::new();
            stream.read_to_string(&mut response).await.expect("reading the response");
            response
        };
        let unknown = fetch(format!("/{secret}/cards/by-name/Not%20A%20Real%20Card")).await;
        assert!(
            unknown.starts_with("HTTP/1.1 404"),
            "unknown card: {unknown}"
        );
        let desktop = fetch(format!("/{secret}/cards/by-name/Forest")).await;
        assert!(
            desktop.starts_with("HTTP/1.1 200"),
            "desktop-written file: {desktop}"
        );
        assert!(desktop.contains("forest jpeg"));
        let printed = fetch(format!("/{secret}/cards/by-name/Forest/printed")).await;
        assert!(
            printed.starts_with("HTTP/1.1 200"),
            "printed card: {printed}"
        );
        assert!(printed.contains("10e"));
        assert!(downloads.lock().unwrap().is_empty());
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }

    #[tokio::test]
    async fn a_failing_card_picture_stays_not_yet_without_crashing() {
        use std::sync::{Arc, Mutex};

        use crate::CardImageDownloader;
        use crate::card_images;

        let page_dir = tempfile::tempdir().unwrap();
        std::fs::write(
            page_dir.path().join("index.html"),
            "<html>verdigris page</html>",
        )
        .expect("index");
        let cards_dir = tempfile::tempdir().unwrap();
        let downloads = Arc::new(Mutex::new(Vec::<String>::new()));
        let recorded = Arc::clone(&downloads);
        let source: Arc<dyn card_images::traits::image_source::ImageSource> =
            Arc::new(move |name: &str| {
                recorded.lock().unwrap().push(name.to_owned());
                Err(card_images::ImageFetchError::Unavailable)
            });
        let downloader = Arc::new(CardImageDownloader::new(
            cards_dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        ));
        let secret = "testsecret1234567890abcd".to_owned();
        let server = Server::from_parts_with_card_images(
            secret.clone(),
            page_dir.path().to_path_buf(),
            cards_dir.path().to_path_buf(),
            Arc::clone(&downloader),
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("binding");
        let address = listener.local_addr().expect("the address");
        let serving = server.clone();
        let handle = tokio::spawn(async move { serving.serve_on(listener).await });
        let fetch = |path: String| async move {
            let mut stream = tokio::net::TcpStream::connect(address).await.expect("connecting");
            let request =
                format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
            stream.write_all(request.as_bytes()).await.expect("writing the request");
            let mut response = String::new();
            stream.read_to_string(&mut response).await.expect("reading the response");
            response
        };
        let failing = fetch(format!("/{secret}/cards/by-name/Lightning%20Bolt")).await;
        assert!(
            failing.starts_with("HTTP/1.1 202"),
            "failing card: {failing}"
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while downloader.is_queued("Lightning Bolt") && std::time::Instant::now() < deadline {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        let failing_again = fetch(format!("/{secret}/cards/by-name/Lightning%20Bolt")).await;
        assert!(
            failing_again.starts_with("HTTP/1.1 202"),
            "failed card again: {failing_again}"
        );
        assert_eq!(
            downloads
                .lock()
                .unwrap()
                .iter()
                .filter(|name| name.as_str() == "Lightning Bolt")
                .count(),
            1
        );
        server.request_shutdown();
        let _outcome = tokio::time::timeout(std::time::Duration::from_secs(10), handle).await;
    }
}
