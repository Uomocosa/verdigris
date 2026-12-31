use crate::{Command, Game, Lobby};

pub fn leave_waiting_game(lobby: &Lobby, code: &str, seat: u32, connection_id: u64) -> bool {
    if seat != 0 {
        return false;
    }
    let normalized = Lobby::normalized_code(code);
    let mut removed: Option<Game> = None;
    {
        let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let can_leave = inner.games.get(&normalized).is_some_and(|game| {
            !game.is_started
                && game
                    .seats
                    .get(usize::try_from(seat).unwrap_or(0))
                    .is_some_and(|occupant| occupant.connection_id == connection_id)
        });
        if can_leave {
            removed = inner.games.remove(&normalized);
            if removed.is_some() {
                inner.version = inner.version.saturating_add(1);
            }
        }
    }
    if let Some(game) = removed {
        let _sent = game.thread.send(Command::Shutdown);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::leave_waiting_game;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        assert!(
            !leave_waiting_game(&lobby, &created.code, 1, 1),
            "only the creator (seat 0) can abandon the waiting game"
        );
        assert!(
            !leave_waiting_game(&lobby, &created.code, 0, 99),
            "a replaced connection cannot abandon it either"
        );
        assert_eq!(lobby.waiting_games().len(), 1);
        assert!(leave_waiting_game(&lobby, &created.code, 0, 1));
        assert_eq!(
            lobby.waiting_games().len(),
            0,
            "the abandoned game leaves the list"
        );
        assert!(!leave_waiting_game(&lobby, &created.code, 0, 1));
    }
}
