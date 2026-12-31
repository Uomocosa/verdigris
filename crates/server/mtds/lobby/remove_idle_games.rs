use crate::web;
use crate::{Command, Game, Lobby};

pub fn remove_idle_games(lobby: &Lobby, now_millis: u64) {
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut idle_codes: Vec<String> = Vec::new();
    for (code, game) in &inner.games {
        if let Some(since) = game.empty_since_millis
            && now_millis.saturating_sub(since) >= web::constants::IDLE_CLOSE_MILLIS
        {
            idle_codes.push(code.clone());
        }
    }
    let mut removed_games: Vec<Game> = Vec::new();
    for code in idle_codes {
        if let Some(game) = inner.games.remove(&code) {
            inner.version = inner.version.saturating_add(1);
            removed_games.push(game);
        }
    }
    drop(inner);
    for game in &removed_games {
        let _sent = game.thread.send(Command::Shutdown);
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::remove_idle_games;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        lobby.disconnect_seat(&created.code, 0, 1);
        remove_idle_games(&lobby, Lobby::now_millis());
        assert_eq!(lobby.waiting_games().len(), 1);
        remove_idle_games(&lobby, Lobby::now_millis().saturating_add(900_000));
        assert_eq!(lobby.waiting_games().len(), 0);
    }
}
