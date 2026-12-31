use crate::{CreatedGame, Lobby, Outbox};

pub fn rejoin_game(
    lobby: &Lobby,
    code: &str,
    seat: u32,
    token: &str,
    outbox: Outbox,
    connection_id: u64,
) -> Result<CreatedGame, String> {
    let normalized = Lobby::normalized_code(code);
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let game = inner
        .games
        .get_mut(&normalized)
        .ok_or_else(|| format!("There is no game {normalized}. Check the code and try again."))?;
    let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
    let occupant = game
        .seats
        .get_mut(seat_index)
        .ok_or_else(|| "That seat does not exist in this game.".to_owned())?;
    if occupant.token.is_empty() || occupant.token != token {
        return Err(
            "That seat is not yours. Join with the game code or start a new game.".to_owned(),
        );
    }
    occupant.outbox = Some(outbox);
    occupant.connection_id = connection_id;
    let token = occupant.token.clone();
    let is_started = game.is_started;
    game.empty_since_millis = None;
    drop(inner);
    Ok(CreatedGame {
        code: normalized,
        seat,
        token,
        is_started,
    })
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::rejoin_game;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        let (again_outbox, _again_receiver) = tokio::sync::mpsc::channel(4);
        let rejoined = rejoin_game(
            &lobby,
            &created.code.to_lowercase(),
            created.seat,
            &created.token,
            again_outbox,
            2,
        )
        .expect("rejoining with the token");
        assert_eq!(rejoined.seat, 0);
        let (bad_outbox, _bad_receiver) = tokio::sync::mpsc::channel(4);
        assert!(rejoin_game(&lobby, &created.code, 0, "wrong token", bad_outbox, 3).is_err());
    }
}
