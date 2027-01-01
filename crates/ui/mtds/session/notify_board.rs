use crate::Session;

pub fn notify_board(session: &mut Session) -> bool {
    if session.change_serial == session.notified_serial {
        return false;
    }
    session.notified_serial = session.change_serial;
    let app = session.board_app.clone();
    let entity = session.board_entity.clone();
    if let (Some(app), Some(entity)) = (app, entity) {
        app.update(|app| {
            let _ = entity.update(app, |_view, cx| cx.notify());
        });
    }
    true
}

#[cfg(test)]
mod tests {
    use verdigris_server::{GameFormat, MagicMatch, ServerMessage};

    use crate::Session;

    use super::notify_board;

    #[test]
    fn test_usage() {
        let mut session = Session::new();
        assert!(!notify_board(&mut session), "nothing happened yet");
        let mut game = MagicMatch::new(
            GameFormat::OneVsOne,
            &["Green-Red".to_owned(), "Blue-Black".to_owned()],
            3,
        )
        .expect("a ready game");
        let view = game.view(0);
        session.handle_server(ServerMessage::View(Box::new(view)), 10);
        assert!(
            notify_board(&mut session),
            "a server message asks for a redraw"
        );
        assert!(
            !notify_board(&mut session),
            "the same message is not sent twice"
        );
    }
}
