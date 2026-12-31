use crate::Lobby;

pub fn disconnect_seat(lobby: &Lobby, code: &str, seat: u32, connection_id: u64) {
    let normalized = Lobby::normalized_code(code);
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(game) = inner.games.get_mut(&normalized) {
        let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
        let is_own_connection =
            game.seats.get(seat_index).is_some_and(|taken| taken.connection_id == connection_id);
        if is_own_connection && let Some(taken) = game.seats.get_mut(seat_index) {
            taken.outbox = None;
            taken.connection_id = 0;
        }
        let nobody_connected = game.seats.iter().all(|seat| seat.outbox.is_none());
        if nobody_connected && game.empty_since_millis.is_none() {
            game.empty_since_millis = Some(Lobby::now_millis());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::disconnect_seat;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        let (new_outbox, _new_receiver) = tokio::sync::mpsc::channel(4);
        lobby
            .rejoin_game(&created.code, created.seat, &created.token, new_outbox, 2)
            .expect("rejoining the seat with a new connection");
        disconnect_seat(&lobby, &created.code, created.seat, 1);
        let outboxes = lobby.all_seat_outboxes(&created.code);
        assert!(
            outboxes[0].is_some(),
            "the old connection ending must not clear the new connection's outbox"
        );
        disconnect_seat(&lobby, &created.code, created.seat, 2);
        assert!(lobby.all_seat_outboxes(&created.code)[0].is_none());
        disconnect_seat(&lobby, "ZZZZ", 0, 1);
        assert_eq!(lobby.waiting_games().len(), 1);
    }
}
