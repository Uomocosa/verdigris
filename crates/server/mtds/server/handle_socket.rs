use crate::{Server, WebSocketConnection};

#[cfg(not(target_family = "wasm"))]
pub async fn handle_socket(server: &Server, mut socket: WebSocketConnection) {
    use std::collections::VecDeque;
    use std::time::Duration;

    use axum::extract::ws::Message;

    use crate::web::constants::{MAX_MESSAGE_BYTES, MAX_MESSAGES_PER_SECOND, OUTBOX_CAPACITY};
    use crate::{ClientMessage, ConnState, ServerMessage};

    let (outbox_tx, mut outbox_rx) = tokio::sync::mpsc::channel::<ServerMessage>(OUTBOX_CAPACITY);
    let mut conn = ConnState {
        code: None,
        seat: 0,
    };
    let mut sent_waiting_version: Option<u64> = None;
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
                                    let _sent = outbox_tx.try_send(reply);
                                }
                            }
                            Err(_) => break 'connection,
                        }
                    }
                    None | Some(Err(_) | Ok(_)) => break 'connection,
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
                if conn.code.is_none() {
                    let version = server.lobby.waiting_version();
                    if sent_waiting_version != Some(version) {
                        sent_waiting_version = Some(version);
                        let _sent = outbox_tx.try_send(ServerMessage::WaitingGames {
                            games: server.lobby.waiting_games(),
                        });
                    }
                }
                if server.stopping.load(std::sync::atomic::Ordering::SeqCst) {
                    break 'connection;
                }
            }
        }
    }
    if let Some(code) = &conn.code {
        server.lobby.disconnect_seat(code, conn.seat);
    }
}

#[cfg(target_family = "wasm")]
pub async fn handle_socket(_server: &Server, _socket: WebSocketConnection) {}

// no test_usage necessary
