use crate::Lobby;

pub fn all_seat_connection_ids(lobby: &Lobby, code: &str) -> Vec<u64> {
    let normalized = Lobby::normalized_code(code);
    let inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    inner.games.get(&normalized).map_or_else(Vec::new, |game| {
        game.seats.iter().map(|seat| seat.connection_id).collect()
    })
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::all_seat_connection_ids;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 7, events).expect("a game");
        assert_eq!(all_seat_connection_ids(&lobby, &created.code), vec![7, 0]);
        assert_eq!(all_seat_connection_ids(&lobby, "ZZZZ"), Vec::<u64>::new());
    }
}
