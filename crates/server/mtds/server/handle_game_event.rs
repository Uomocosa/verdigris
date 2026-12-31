use crate::{GameEvent, GameEventKind, Server, ServerMessage};

pub fn handle_game_event(server: &Server, event: GameEvent) {
    match event.kind {
        GameEventKind::Views(views) => {
            if let Some((_, first)) = views.first() {
                server.lobby.note_game_over(&event.code, first.is_game_over);
            }
            let outboxes = server.lobby.all_seat_outboxes(&event.code);
            for (seat, view) in views {
                let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
                if let Some(Some(outbox)) = outboxes.get(seat_index) {
                    let _sent = outbox.try_send(ServerMessage::View(Box::new(view)));
                }
            }
        }
        GameEventKind::RefusedTo { seat, text } => {
            let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
            let outboxes = server.lobby.all_seat_outboxes(&event.code);
            if let Some(Some(outbox)) = outboxes.get(seat_index) {
                let _sent = outbox.try_send(ServerMessage::Refused { text });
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
    use crate::{GameEvent, GameEventKind, GameFormat, Server};

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let (outbox, mut received) = tokio::sync::mpsc::channel(4);
        let created =
            server.lobby.create_game(GameFormat::OneVsOne, None, outbox, events).expect("a game");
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
    }
}
