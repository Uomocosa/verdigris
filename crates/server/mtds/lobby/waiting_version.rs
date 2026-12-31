use crate::Lobby;

pub fn waiting_version(lobby: &Lobby) -> u64 {
    let inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    inner.version
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::waiting_version;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let before = waiting_version(&lobby);
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        assert!(waiting_version(&lobby) > before);
    }
}
