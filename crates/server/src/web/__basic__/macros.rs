#[cfg(test)]
macro_rules! receive_message {
    ($client:expr) => {{
        let mut received_message: Option<crate::ServerMessage> = None;
        loop {
            match tokio::time::timeout(std::time::Duration::from_secs(10), $client.next()).await {
                Ok(Some(Ok(tokio_tungstenite::tungstenite::Message::Binary(bytes)))) => {
                    match postcard::from_bytes::<crate::ServerMessage>(&bytes) {
                        Ok(message) => {
                            received_message = Some(message);
                            break;
                        }
                        Err(_) => {}
                    }
                }
                Ok(Some(Ok(_))) => {}
                _ => break,
            }
        }
        received_message
    }};
}

#[cfg(test)]
macro_rules! receive_view_message {
    ($client:expr) => {{
        let mut received_view: Option<Box<crate::View>> = None;
        loop {
            match receive_message!($client) {
                Some(crate::ServerMessage::View(view)) => {
                    received_view = Some(view);
                    break;
                }
                Some(_) => {}
                None => break,
            }
        }
        received_view
    }};
}

#[cfg(test)]
macro_rules! send_client {
    ($client:expr, $message:expr) => {{
        let bytes = postcard::to_allocvec(&$message).expect("serializing");
        $client
            .send(tokio_tungstenite::tungstenite::Message::Binary(
                bytes.into(),
            ))
            .await
            .expect("sending");
    }};
}

#[cfg(test)]
macro_rules! start_test_server {
    ($dir_name:expr) => {{
        let dir = std::env::temp_dir().join($dir_name);
        let _cleaned = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a temp page dir");
        std::fs::write(dir.join("index.html"), "<html>verdigris page</html>").expect("index");
        let secret = "testsecret1234567890abcd".to_owned();
        let server =
            crate::Server::from_parts(secret.clone(), dir, std::path::PathBuf::from("cards"));
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("binding");
        let address = listener.local_addr().expect("the address");
        let serving = server.clone();
        let handle = tokio::spawn(async move { serving.serve_on(listener).await });
        (server, secret, address, handle)
    }};
}

#[cfg(test)]
macro_rules! make_game {
    ($address:expr, $secret:expr) => {{
        let (mut first, _) =
            tokio_tungstenite::connect_async(format!("ws://{}/{}", $address, $secret))
                .await
                .expect("first socket");
        send_client!(
            first,
            crate::ClientMessage::CreateGame {
                format: crate::GameFormat::OneVsOne,
                deck: None,
            }
        );
        let game_code;
        let game_token;
        loop {
            match receive_message!(first) {
                Some(crate::ServerMessage::Joined { code, token, .. }) => {
                    game_code = code;
                    game_token = token;
                    break;
                }
                Some(_) => {}
                None => panic!("create was not answered"),
            }
        }
        let (mut second, _) =
            tokio_tungstenite::connect_async(format!("ws://{}/{}", $address, $secret))
                .await
                .expect("second socket");
        send_client!(
            second,
            crate::ClientMessage::JoinGame {
                code: game_code.clone(),
                deck: None,
            }
        );
        loop {
            match receive_message!(second) {
                Some(crate::ServerMessage::Joined { .. }) => break,
                Some(_) => {}
                None => panic!("join was not answered"),
            }
        }
        (game_code, game_token, first, second)
    }};
}

#[cfg(test)]
pub(crate) use make_game;
#[cfg(test)]
pub(crate) use receive_message;
#[cfg(test)]
pub(crate) use receive_view_message;
#[cfg(test)]
pub(crate) use send_client;
#[cfg(test)]
pub(crate) use start_test_server;
