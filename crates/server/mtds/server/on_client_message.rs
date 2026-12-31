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
            match server.lobby.create_game(format, deck, outbox.clone(), events) {
                Ok(created) => server.joined_reply(conn, created),
                Err(text) => refused(text),
            }
        }
        ClientMessage::JoinGame { code, deck } => {
            if conn.code.is_some() {
                return refused(
                    "You are already in a game. Leave it before joining another.".to_owned(),
                );
            }
            match server.lobby.join_game(&code, deck, outbox.clone()) {
                Ok(created) => server.joined_reply(conn, created),
                Err(text) => refused(text),
            }
        }
        ClientMessage::Rejoin { code, seat, token } => {
            if conn.code.is_some() {
                return refused("You are already in a game.".to_owned());
            }
            match server.lobby.rejoin_game(&code, seat, &token, outbox.clone()) {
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
            match server.lobby.mark_new_game_request(code, conn.seat) {
                Ok(true) => server.forward_command(
                    conn,
                    Command::Restart {
                        seed: Lobby::new_seed(),
                    },
                ),
                Ok(false) => {
                    refused("Waiting for the other player to ask for a new game too.".to_owned())
                }
                Err(text) => refused(text),
            }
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
}
