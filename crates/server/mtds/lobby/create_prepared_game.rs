use verdigris_rule_engine::testing;
use verdigris_rule_engine::turns;

use crate::web;
use crate::{CreatedGame, EventSender, Game, GameFormat, GameThread, Lobby, PreparedGame, Seat};

pub fn create_prepared_game(
    lobby: &Lobby,
    turn_number: u32,
    step: turns::Step,
    setups: [testing::PlayerSetup; 2],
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
    let thread = GameThread::from_spawn(code.clone(), events);
    inner.version = inner.version.saturating_add(1);
    inner.games.insert(
        code.clone(),
        Game {
            format: GameFormat::OneVsOne,
            seats: vec![
                Seat {
                    token: String::new(),
                    deck: None,
                    outbox: None,
                    connection_id: 0,
                    has_asked_new_game: false,
                },
                Seat {
                    token: String::new(),
                    deck: None,
                    outbox: None,
                    connection_id: 0,
                    has_asked_new_game: false,
                },
            ],
            is_started: false,
            is_over: false,
            thread,
            empty_since_millis: None,
            prepared: Some(PreparedGame {
                turn_number,
                step,
                setups,
            }),
        },
    );
    drop(inner);
    Ok(CreatedGame {
        code,
        seat: 0,
        token: String::new(),
        is_started: false,
    })
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{P1, P2};
    use verdigris_rule_engine::turns;

    use crate::{GameFormat, Lobby};

    use super::create_prepared_game;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created = create_prepared_game(&lobby, 1, turns::Step::PrecombatMain, [P1, P2], events)
            .expect("a prepared game");
        assert_eq!(created.code.len(), 4);
        assert!(!created.is_started);
        let games = lobby.waiting_games();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].format, GameFormat::OneVsOne);
    }
}
