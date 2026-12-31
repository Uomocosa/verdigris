use crate::Lobby;

pub fn is_current_connection(lobby: &Lobby, code: &str, seat: u32, connection_id: u64) -> bool {
    if connection_id == 0 {
        return false;
    }
    let normalized = Lobby::normalized_code(code);
    let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
    lobby
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .games
        .get(&normalized)
        .and_then(|game| game.seats.get(seat_index))
        .is_some_and(|taken| taken.connection_id == connection_id && taken.outbox.is_some())
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::is_current_connection;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        assert!(is_current_connection(&lobby, &created.code, 0, 1));
        assert!(!is_current_connection(&lobby, &created.code, 0, 2));
        assert!(!is_current_connection(&lobby, &created.code, 0, 0));
        let (again_outbox, _again_receiver) = tokio::sync::mpsc::channel(4);
        lobby.rejoin_game(&created.code, 0, &created.token, again_outbox, 2).expect("rejoining");
        assert!(!is_current_connection(&lobby, &created.code, 0, 1));
        assert!(is_current_connection(&lobby, &created.code, 0, 2));
        lobby.disconnect_seat(&created.code, 0, 2);
        assert!(!is_current_connection(&lobby, &created.code, 0, 2));
    }
}
