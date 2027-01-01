use crate::{Command, CreatedGame, GameFormat, Lobby, MagicMatch, Outbox};

pub fn join_game(
    lobby: &Lobby,
    code: &str,
    deck: Option<String>,
    outbox: Outbox,
    connection_id: u64,
) -> Result<CreatedGame, String> {
    let normalized = Lobby::normalized_code(code);
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let game = inner
        .games
        .get_mut(&normalized)
        .ok_or_else(|| format!("There is no game {normalized}. Check the code and try again."))?;
    let seat = game
        .seats
        .iter()
        .position(|seat| seat.token.is_empty())
        .ok_or_else(|| "That game is already full.".to_owned())?;
    let token = Lobby::new_token()?;
    if let Some(taken) = game.seats.get_mut(seat) {
        taken.token.clone_from(&token);
        taken.deck = deck;
        taken.outbox = Some(outbox);
        taken.connection_id = connection_id;
    }
    let is_full = game.seats.iter().all(|seat| !seat.token.is_empty());
    if is_full && !game.is_started {
        game.is_started = true;
        let mut decks: Vec<String> = Vec::new();
        for seat in &game.seats {
            let name = match &seat.deck {
                Some(name) => name.clone(),
                None => MagicMatch::ready_deck_names(game.format)
                    .into_iter()
                    .find(|candidate| !decks.contains(candidate))
                    .unwrap_or_default(),
            };
            decks.push(name);
        }
        let format: GameFormat = game.format;
        let seed = Lobby::new_seed()?;
        let dispatch_result = if let Some(prepared) = &game.prepared {
            game.thread.send(Command::StartPrepared {
                turn_number: prepared.turn_number,
                step: prepared.step,
                setups: Box::new(prepared.setups.clone()),
            })
        } else {
            game.thread.send(Command::Start {
                format,
                decks,
                seed,
            })
        };
        inner.version = inner.version.saturating_add(1);
        drop(inner);
        return match dispatch_result {
            Ok(()) => Ok(CreatedGame {
                code: normalized,
                seat: u32::try_from(seat).unwrap_or(u32::MAX),
                token,
                is_started: true,
            }),
            Err(_) => Err("That game is no longer available. Start a new game.".to_owned()),
        };
    }
    let is_started = game.is_started;
    drop(inner);
    Ok(CreatedGame {
        code: normalized,
        seat: u32::try_from(seat).unwrap_or(u32::MAX),
        token,
        is_started,
    })
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::join_game;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        let (second_outbox, _second_receiver) = tokio::sync::mpsc::channel(4);
        let joined = join_game(&lobby, &created.code, None, second_outbox, 2).expect("joining");
        assert_eq!(joined.seat, 1);
        assert!(joined.is_started);
        let (third_outbox, _third_receiver) = tokio::sync::mpsc::channel(4);
        assert_eq!(
            join_game(&lobby, &created.code, None, third_outbox, 3),
            Err("That game is already full.".to_owned())
        );
    }
}
