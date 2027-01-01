use crate::web;
use crate::{CreatedGame, EventSender, Game, GameFormat, GameThread, Lobby, Outbox, Seat};

pub fn create_game(
    lobby: &Lobby,
    format: GameFormat,
    deck: Option<String>,
    outbox: Outbox,
    connection_id: u64,
    events: EventSender,
) -> Result<CreatedGame, String> {
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if inner.games.len() >= web::constants::MAX_GAMES {
        return Err(
            "The server is full: 20 games are already running. Try again later.".to_owned(),
        );
    }
    let mut code = Lobby::new_code()?;
    let mut attempts: u32 = 0;
    while inner.games.contains_key(&code) {
        attempts = attempts.saturating_add(1);
        if attempts > 32 {
            return Err("Could not find a free game code. Try again.".to_owned());
        }
        code = Lobby::new_code()?;
    }
    let token = Lobby::new_token()?;
    let seat_count = usize::try_from(format.players()).unwrap_or(0);
    let mut seats = Vec::new();
    for _ in 0..seat_count {
        seats.push(Seat {
            token: String::new(),
            deck: None,
            outbox: None,
            connection_id: 0,
            has_asked_new_game: false,
        });
    }
    if let Some(first) = seats.first_mut() {
        first.token.clone_from(&token);
        first.deck = deck;
        first.outbox = Some(outbox);
        first.connection_id = connection_id;
    }
    let thread = GameThread::from_spawn(code.clone(), events);
    inner.version = inner.version.saturating_add(1);
    inner.games.insert(
        code.clone(),
        Game {
            format,
            seats,
            is_started: false,
            is_over: false,
            thread,
            empty_since_millis: None,
            prepared: None,
        },
    );
    drop(inner);
    Ok(CreatedGame {
        code,
        seat: 0,
        token,
        is_started: false,
    })
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby};

    use super::create_game;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            create_game(&lobby, GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        assert_eq!(created.seat, 0);
        assert_eq!(created.code.len(), 4);
        assert_eq!(created.token.len(), 32);
        assert!(!created.is_started);
    }
}
