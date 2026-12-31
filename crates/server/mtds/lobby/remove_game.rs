use crate::{Command, Lobby};

pub fn remove_game(lobby: &Lobby, code: &str) {
    let normalized = Lobby::normalized_code(code);
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(game) = inner.games.remove(&normalized) {
        inner.version = inner.version.saturating_add(1);
        let _sent = game.thread.send(Command::Shutdown);
        drop(inner);
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::remove_game;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        remove_game(&lobby, &created.code);
        assert_eq!(lobby.waiting_games().len(), 0);
        remove_game(&lobby, &created.code);
        assert_eq!(lobby.waiting_games().len(), 0);
    }
}
