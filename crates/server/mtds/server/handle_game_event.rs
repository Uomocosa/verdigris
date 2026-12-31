use crate::{GameEvent, GameEventKind, Server, ServerMessage};

pub fn handle_game_event(server: &Server, event: GameEvent) {
    match event.kind {
        GameEventKind::Views(views) => {
            if let Some((_, first)) = views.first() {
                server.lobby.note_game_over(&event.code, first.is_game_over);
            }
            let outboxes = server.lobby.all_seat_outboxes(&event.code);
            let connection_ids = server.lobby.all_seat_connection_ids(&event.code);
            for (seat, view) in views {
                let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
                if let Some(Some(outbox)) = outboxes.get(seat_index)
                    && outbox.try_send(ServerMessage::View(Box::new(view))).is_err()
                {
                    let connection_id = connection_ids.get(seat_index).copied().unwrap_or(0);
                    server.lobby.disconnect_seat(&event.code, seat, connection_id);
                }
            }
        }
        GameEventKind::RefusedTo { seat, text } => {
            let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
            let outboxes = server.lobby.all_seat_outboxes(&event.code);
            if let Some(Some(outbox)) = outboxes.get(seat_index)
                && outbox.try_send(ServerMessage::Refused { text }).is_err()
            {
                let connection_ids = server.lobby.all_seat_connection_ids(&event.code);
                let connection_id = connection_ids.get(seat_index).copied().unwrap_or(0);
                server.lobby.disconnect_seat(&event.code, seat, connection_id);
            }
        }
        GameEventKind::Crashed { text } => {
            for outbox in server.lobby.all_seat_outboxes(&event.code).into_iter().flatten() {
                let _sent = outbox.try_send(ServerMessage::Closed { text: text.clone() });
            }
            server.lobby.remove_game(&event.code);
        }
        GameEventKind::Failed { text } => {
            for outbox in server.lobby.all_seat_outboxes(&event.code).into_iter().flatten() {
                let _sent = outbox.try_send(ServerMessage::Refused { text: text.clone() });
            }
            server.lobby.remove_game(&event.code);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::handle_game_event;
    use crate::{EngineHost, GameEvent, GameEventKind, GameFormat, Server, ServerMessage, View};

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let (outbox, mut received) = tokio::sync::mpsc::channel(4);
        let created = server
            .lobby
            .create_game(GameFormat::OneVsOne, None, outbox, 1, events)
            .expect("a game");
        handle_game_event(
            &server,
            GameEvent {
                code: created.code,
                kind: GameEventKind::Crashed {
                    text: "The game crashed.".to_owned(),
                },
            },
        );
        assert_eq!(server.lobby.waiting_games().len(), 0);
        assert!(matches!(
            received.try_recv(),
            Ok(crate::ServerMessage::Closed { .. })
        ));
        let (more_events, _more_event_receiver) = tokio::sync::mpsc::channel(4);
        let (full_outbox, _full_receiver) = tokio::sync::mpsc::channel(1);
        let stored = full_outbox.clone();
        let second = server
            .lobby
            .create_game(GameFormat::OneVsOne, None, full_outbox, 1, more_events)
            .expect("a game");
        assert!(stored.try_send(ServerMessage::WaitingGames { games: Vec::new() }).is_ok());
        let mut host = EngineHost::new_two_player();
        let board = host.snapshot(0);
        let view = View::from_snapshot(&board, 0, 0, Vec::new());
        handle_game_event(
            &server,
            GameEvent {
                code: second.code.clone(),
                kind: GameEventKind::Views(vec![(0, view)]),
            },
        );
        assert!(
            server.lobby.all_seat_outboxes(&second.code)[0].is_none(),
            "a full outbox must close the seat's connection, not drop the view"
        );
    }
}
