use crate::{Lobby, WaitingGame};

pub fn waiting_games(lobby: &Lobby) -> Vec<WaitingGame> {
    let inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    inner
        .games
        .iter()
        .filter(|(_, game)| !game.is_started)
        .map(|(code, game)| WaitingGame {
            code: code.clone(),
            format: game.format,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::waiting_games;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        let waiting = waiting_games(&lobby);
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].code, created.code);
        assert_eq!(waiting[0].format, GameFormat::OneVsOne);
    }
}
