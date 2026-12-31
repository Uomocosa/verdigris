use crate::{ClientMessage, Command, ConnState, Lobby, Outbox, Server, ServerMessage};

pub fn on_client_message(
    server: &Server,
    conn: &mut ConnState,
    message: ClientMessage,
    outbox: &Outbox,
) -> Vec<ServerMessage> {
    let refused = |text: String| vec![ServerMessage::Refused { text }];
    match message {
        ClientMessage::ListGames => vec![ServerMessage::WaitingGames {
            games: server.lobby.waiting_games(),
        }],
        ClientMessage::CreateGame { format, deck } => {
            if conn.code.is_some() {
                return refused(
                    "You are already in a game. Leave it before starting another.".to_owned(),
                );
            }
            let Some(events) = server.events_sender() else {
                return refused("The server is not ready yet. Try again in a moment.".to_owned());
            };
            match server.lobby.create_game(format, deck, outbox.clone(), conn.connection_id, events)
            {
                Ok(created) => {
                    server.queue_cards_for_game(&created.code);
                    server.joined_reply(conn, created)
                }
                Err(text) => refused(text),
            }
        }
        ClientMessage::JoinGame { code, deck } => {
            if conn.code.is_some() {
                return refused(
                    "You are already in a game. Leave it before joining another.".to_owned(),
                );
            }
            match server.lobby.join_game(&code, deck, outbox.clone(), conn.connection_id) {
                Ok(created) => {
                    server.queue_cards_for_game(&created.code);
                    server.joined_reply(conn, created)
                }
                Err(text) => refused(text),
            }
        }
        ClientMessage::Rejoin { code, seat, token } => {
            if conn.code.is_some() {
                return refused("You are already in a game.".to_owned());
            }
            match server.lobby.rejoin_game(&code, seat, &token, outbox.clone(), conn.connection_id)
            {
                Ok(created) => server.joined_reply(conn, created),
                Err(text) => refused(text),
            }
        }
        ClientMessage::TakeMoves {
            revision,
            moves,
            amounts,
        } => server.forward_command(
            conn,
            Command::Take {
                seat: conn.seat,
                revision,
                moves,
                amounts,
            },
        ),
        ClientMessage::NewGame => {
            let Some(code) = &conn.code else {
                return refused("You are not in a game.".to_owned());
            };
            if !server.lobby.is_current_connection(code, conn.seat, conn.connection_id) {
                return refused(
                    "This connection is no longer your seat. Reconnect to keep playing.".to_owned(),
                );
            }
            match server.lobby.mark_new_game_request(code, conn.seat) {
                Ok(true) => match Lobby::new_seed() {
                    Ok(seed) => server.forward_command(conn, Command::Restart { seed }),
                    Err(text) => refused(text),
                },
                Ok(false) => {
                    refused("Waiting for the other player to ask for a new game too.".to_owned())
                }
                Err(text) => refused(text),
            }
        }
        ClientMessage::LeaveGame => {
            if let Some(code) = conn.code.clone()
                && server.lobby.leave_waiting_game(&code, conn.seat, conn.connection_id)
            {
                conn.code = None;
            }
            Vec::new()
        }
        ClientMessage::SetAutoPass { enabled } => server.forward_command(
            conn,
            Command::SetAutoPass {
                seat: conn.seat,
                is_auto_pass_enabled: enabled,
            },
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::on_client_message;
    use crate::{ClientMessage, ConnState, GameFormat, Server, ServerMessage};

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        {
            let mut slot = server.events.lock().expect("events slot");
            *slot = Some(events);
        }
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let mut conn = ConnState {
            code: None,
            seat: 0,
            connection_id: 1,
        };
        let replies = on_client_message(
            &server,
            &mut conn,
            ClientMessage::CreateGame {
                format: GameFormat::OneVsOne,
                deck: None,
            },
            &outbox,
        );
        assert!(matches!(
            replies.first(),
            Some(ServerMessage::Joined { seat: 0, .. })
        ));
        assert_eq!(replies.len(), 2);
        assert!(conn.code.is_some());
        let again = on_client_message(
            &server,
            &mut conn,
            ClientMessage::CreateGame {
                format: GameFormat::OneVsOne,
                deck: None,
            },
            &outbox,
        );
        assert!(matches!(again.first(), Some(ServerMessage::Refused { .. })));
        let list = on_client_message(&server, &mut conn, ClientMessage::ListGames, &outbox);
        assert!(matches!(
            list.first(),
            Some(ServerMessage::WaitingGames { .. })
        ));
    }

    #[test]
    fn leaving_abandons_the_waiting_game() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        {
            let mut slot = server.events.lock().expect("events slot");
            *slot = Some(events);
        }
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let mut conn = ConnState {
            code: None,
            seat: 0,
            connection_id: 1,
        };
        let replies = on_client_message(
            &server,
            &mut conn,
            ClientMessage::CreateGame {
                format: GameFormat::OneVsOne,
                deck: None,
            },
            &outbox,
        );
        assert!(matches!(
            replies.first(),
            Some(ServerMessage::Joined { .. })
        ));
        assert_eq!(server.lobby.waiting_games().len(), 1);
        let replies = on_client_message(&server, &mut conn, ClientMessage::LeaveGame, &outbox);
        assert_eq!(replies, Vec::new());
        assert_eq!(conn.code, None);
        assert!(
            server.lobby.waiting_games().is_empty(),
            "the abandoned game is no longer joinable"
        );
    }

    #[test]
    fn a_replaced_connection_can_no_longer_act() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        {
            let mut slot = server.events.lock().expect("events slot");
            *slot = Some(events);
        }
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let mut old_conn = ConnState {
            code: None,
            seat: 0,
            connection_id: 1,
        };
        let replies = on_client_message(
            &server,
            &mut old_conn,
            ClientMessage::CreateGame {
                format: GameFormat::OneVsOne,
                deck: None,
            },
            &outbox,
        );
        let seat_token = match replies.first() {
            Some(ServerMessage::Joined { token, .. }) => token.clone(),
            other => panic!("expected Joined, got {other:?}"),
        };
        let code = old_conn.code.clone().expect("the game code");
        let (second_outbox, _second_receiver) = tokio::sync::mpsc::channel(4);
        let mut second_conn = ConnState {
            code: None,
            seat: 0,
            connection_id: 2,
        };
        let joined_second = on_client_message(
            &server,
            &mut second_conn,
            ClientMessage::JoinGame {
                code: code.clone(),
                deck: None,
            },
            &second_outbox,
        );
        assert!(matches!(
            joined_second.first(),
            Some(ServerMessage::Joined { seat: 1, .. })
        ));
        let (new_outbox, _new_receiver) = tokio::sync::mpsc::channel(4);
        let mut new_conn = ConnState {
            code: None,
            seat: 0,
            connection_id: 3,
        };
        let rejoined = on_client_message(
            &server,
            &mut new_conn,
            ClientMessage::Rejoin {
                code,
                seat: 0,
                token: seat_token,
            },
            &new_outbox,
        );
        assert!(matches!(
            rejoined.first(),
            Some(ServerMessage::Joined { seat: 0, .. })
        ));
        for stale in [
            ClientMessage::TakeMoves {
                revision: 0,
                moves: vec![1],
                amounts: Vec::new(),
            },
            ClientMessage::SetAutoPass { enabled: true },
            ClientMessage::NewGame,
        ] {
            let replies = on_client_message(&server, &mut old_conn, stale, &outbox);
            match replies.first() {
                Some(ServerMessage::Refused { text }) => assert!(
                    text.contains("no longer"),
                    "stale connection refused for the wrong reason: {text}"
                ),
                other => panic!("stale connection was not refused, got {other:?}"),
            }
        }
    }
}
