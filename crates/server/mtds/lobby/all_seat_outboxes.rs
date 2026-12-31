use crate::{Lobby, Outbox};

pub fn all_seat_outboxes(lobby: &Lobby, code: &str) -> Vec<Option<Outbox>> {
    let normalized = Lobby::normalized_code(code);
    let inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    inner.games.get(&normalized).map_or_else(Vec::new, |game| {
        game.seats.iter().map(|seat| seat.outbox.clone()).collect()
    })
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::all_seat_outboxes;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        let outboxes = all_seat_outboxes(&lobby, &created.code);
        assert_eq!(outboxes.len(), 2);
        assert!(outboxes[0].is_some());
        assert!(outboxes[1].is_none());
    }
}
