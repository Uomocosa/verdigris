use crate::{Command, ConnState, CreatedGame, Server, ServerMessage};

pub fn joined_reply(
    server: &Server,
    conn: &mut ConnState,
    created: CreatedGame,
) -> Vec<ServerMessage> {
    let mut replies = vec![ServerMessage::Joined {
        code: created.code.clone(),
        seat: created.seat,
        token: created.token,
    }];
    if created.is_started {
        let _sent =
            server.lobby.send_to_thread(&created.code, Command::Refresh { seat: created.seat });
    } else {
        replies.push(ServerMessage::WaitingForOtherPlayer);
    }
    conn.code = Some(created.code);
    conn.seat = created.seat;
    replies
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::joined_reply;
    use crate::{ConnState, CreatedGame, Server, ServerMessage};

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let mut conn = ConnState {
            code: None,
            seat: 0,
            connection_id: 1,
        };
        let replies = joined_reply(
            &server,
            &mut conn,
            CreatedGame {
                code: "TEST".to_owned(),
                seat: 0,
                token: "token".to_owned(),
                is_started: false,
            },
        );
        assert!(matches!(
            replies.first(),
            Some(ServerMessage::Joined { seat: 0, .. })
        ));
        assert_eq!(conn.code.as_deref(), Some("TEST"));
    }
}
