use crate::Lobby;

pub fn mark_new_game_request(lobby: &Lobby, code: &str, seat: u32) -> Result<bool, String> {
    let normalized = Lobby::normalized_code(code);
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let game = inner
        .games
        .get_mut(&normalized)
        .ok_or_else(|| format!("There is no game {normalized}. Check the code and try again."))?;
    if !game.is_over {
        return Err("You can start a new game only when this game is over.".to_owned());
    }
    let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
    let taken = game
        .seats
        .get_mut(seat_index)
        .ok_or_else(|| "That seat does not exist in this game.".to_owned())?;
    taken.has_asked_new_game = true;
    let has_every_seat_asked =
        game.seats.iter().all(|seat| seat.token.is_empty() || seat.has_asked_new_game);
    let has_two_players = game.seats.iter().filter(|seat| !seat.token.is_empty()).count() >= 2;
    if has_every_seat_asked && has_two_players {
        for seat in &mut game.seats {
            seat.has_asked_new_game = false;
        }
        game.is_over = false;
        drop(inner);
        return Ok(true);
    }
    drop(inner);
    Ok(false)
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::mark_new_game_request;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        assert!(mark_new_game_request(&lobby, &created.code, 0).is_err());
        lobby.note_game_over(&created.code, true);
        let (second_outbox, _second_receiver) = tokio::sync::mpsc::channel(4);
        lobby.join_game(&created.code, None, second_outbox, 2).expect("joining");
        lobby.note_game_over(&created.code, true);
        assert_eq!(mark_new_game_request(&lobby, &created.code, 0), Ok(false));
        assert_eq!(mark_new_game_request(&lobby, &created.code, 1), Ok(true));
    }
}
