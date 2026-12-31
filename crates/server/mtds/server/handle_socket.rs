use crate::{Server, WebSocketConnection};

#[cfg(not(target_family = "wasm"))]
pub async fn handle_socket(server: &Server, mut socket: WebSocketConnection) {
    use std::collections::VecDeque;
    use std::time::Duration;

    use axum::extract::ws::Message;

    use crate::web::constants::{MAX_MESSAGE_BYTES, MAX_MESSAGES_PER_SECOND, OUTBOX_CAPACITY};
    use crate::{ClientMessage, ConnState, ServerMessage};

    let (outbox_tx, mut outbox_rx) = tokio::sync::mpsc::channel::<ServerMessage>(OUTBOX_CAPACITY);
    let connection_id = server
        .next_connection_id
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        .saturating_add(1);
    let mut conn = ConnState {
        code: None,
        seat: 0,
        connection_id,
    };
    let mut sent_waiting_version: Option<u64> = None;
    let mut sent_closed_on_stop = false;
    let mut window: VecDeque<tokio::time::Instant> = VecDeque::new();
    'connection: loop {
        tokio::select! {
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Binary(bytes))) => {
                        if bytes.len() > MAX_MESSAGE_BYTES {
                            break 'connection;
                        }
                        let now = tokio::time::Instant::now();
                        while window.front().is_some_and(|earliest| {
                            now.saturating_duration_since(*earliest) >= Duration::from_secs(1)
                        }) {
                            window.pop_front();
                        }
                        if window.len() >= MAX_MESSAGES_PER_SECOND {
                            break 'connection;
                        }
                        window.push_back(now);
                        match postcard::from_bytes::<ClientMessage>(&bytes) {
                            Ok(client) => {
                                let replies =
                                    server.on_client_message(&mut conn, client, &outbox_tx);
                                for reply in replies {
                                    if outbox_tx.try_send(reply).is_err() {
                                        break 'connection;
                                    }
                                }
                            }
                            Err(_) => break 'connection,
                        }
                    }
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                    None
                    | Some(Err(_) | Ok(Message::Text(_) | Message::Close(_))) => {
                        break 'connection;
                    }
                }
            }
            outgoing = outbox_rx.recv() => {
                match outgoing {
                    Some(message) => {
                        let bytes = postcard::to_allocvec(&message).unwrap_or_default();
                        if socket.send(Message::Binary(bytes.into())).await.is_err() {
                            break 'connection;
                        }
                    }
                    None => break 'connection,
                }
            }
            () = tokio::time::sleep(Duration::from_millis(100)) => {
                if let Some(code) = &conn.code
                    && !server.lobby.is_current_connection(code, conn.seat, conn.connection_id)
                {
                    break 'connection;
                }
                if conn.code.is_none() {
                    let version = server.lobby.waiting_version();
                    if sent_waiting_version != Some(version) {
                        sent_waiting_version = Some(version);
                        let waiting = ServerMessage::WaitingGames {
                            games: server.lobby.waiting_games(),
                        };
                        if outbox_tx.try_send(waiting).is_err() {
                            break 'connection;
                        }
                    }
                }
                if server.stopping.load(std::sync::atomic::Ordering::SeqCst) {
                    if sent_closed_on_stop { break 'connection; }
                    sent_closed_on_stop = true;
                    server.lobby.stop_all_games("The server is stopping. Start a new game later.");
                }
            }
        }
    }
    if let Some(code) = &conn.code {
        server.lobby.disconnect_seat(code, conn.seat, conn.connection_id);
    }
}

#[cfg(target_family = "wasm")]
pub async fn handle_socket(_server: &Server, _socket: WebSocketConnection) {}

// no test_usage necessary
