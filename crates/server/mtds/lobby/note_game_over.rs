use crate::Lobby;

pub fn note_game_over(lobby: &Lobby, code: &str, is_game_over: bool) {
    let normalized = Lobby::normalized_code(code);
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(game) = inner.games.get_mut(&normalized) {
        game.is_over = is_game_over;
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::note_game_over;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        note_game_over(&lobby, &created.code, true);
        assert_eq!(lobby.mark_new_game_request(&created.code, 0), Ok(false));
        note_game_over(&lobby, &created.code, false);
        assert!(lobby.mark_new_game_request(&created.code, 0).is_err());
    }
}
