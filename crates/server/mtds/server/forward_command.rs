use crate::{Command, ConnState, Server, ServerMessage};

pub fn forward_command(server: &Server, conn: &ConnState, command: Command) -> Vec<ServerMessage> {
    let Some(code) = &conn.code else {
        return vec![ServerMessage::Refused {
            text: "Join a game first.".to_owned(),
        }];
    };
    if !server.lobby.is_current_connection(code, conn.seat, conn.connection_id) {
        return vec![ServerMessage::Refused {
            text: "This connection is no longer your seat. Reconnect to keep playing.".to_owned(),
        }];
    }
    match server.lobby.send_to_thread(code, command) {
        Ok(()) => Vec::new(),
        Err(text) => vec![ServerMessage::Refused { text }],
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::forward_command;
    use crate::{Command, ConnState, Server, ServerMessage};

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
        let replies = forward_command(&server, &conn, Command::Shutdown);
        assert!(matches!(
            replies.first(),
            Some(ServerMessage::Refused { .. })
        ));
        conn.code = Some("TEST".to_owned());
        let refused = forward_command(&server, &conn, Command::Shutdown);
        assert!(matches!(
            refused.first(),
            Some(ServerMessage::Refused { .. })
        ));
    }
}
