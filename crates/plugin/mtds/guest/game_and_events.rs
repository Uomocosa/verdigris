use crate::Waiting;
use crate::basic::structs::{Call, Reply};
use crate::events::Events;
use crate::game::Game;
use crate::guest::Guest;
use magic_vocabulary::logic::Outcome;

pub fn game_and_events<F>(input: &[u8], mut rule: F) -> Vec<u8>
where
    F: FnMut(&Game, &Events) -> Result<Outcome, Waiting>,
{
    let call: Call = postcard::from_bytes(input).unwrap_or_default();
    let events = Events {
        events: call.events,
    };
    let reply = match rule(&call.game, &events) {
        Ok(outcome) => Reply {
            outcome,
            questions: Vec::new(),
        },
        Err(waiting) => Reply {
            outcome: Outcome::nothing(),
            questions: Guest::questions_of(&waiting),
        },
    };
    postcard::to_allocvec(&reply).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::Waiting;
    use crate::basic::structs::{Call, GuestAnswer, PlayerSnapshot, Reply};
    use crate::events::Events;
    use crate::game::Game;
    use magic_vocabulary::logic::{Action, ComponentIdentity as _, EventById, Outcome};
    use magic_vocabulary::terms;

    use super::game_and_events;

    #[test]
    fn test_usage() {
        fn choose_defending_player(game: &Game, _events: &Events) -> Result<Outcome, Waiting> {
            let Some(attacking_player) = game.active_player() else {
                return Ok(Outcome::nothing());
            };
            let opponents = game.opponents_of(attacking_player.id);
            let chosen = game.ask_one_of(attacking_player.id, &opponents)?;
            Ok(Outcome {
                actions: vec![Action::becomes(*chosen, terms::DefendingPlayer::ID, true)],
            })
        }

        let snapshot = |handle: u32| PlayerSnapshot { handle, life: 20 };
        let game_snapshot = Game {
            players: vec![snapshot(1), snapshot(2), snapshot(3)],
            active_player: Some(2),
            ..Game::default()
        };
        let call = Call {
            events: vec![EventById::lose_game(terms::PlayerId(Entity::from_bits(2)))],
            game: game_snapshot.clone(),
        };
        let input = postcard::to_allocvec(&call).unwrap();
        let reply: Reply =
            postcard::from_bytes(&game_and_events::<_>(&input, choose_defending_player)).unwrap();
        assert_eq!(reply.questions.len(), 1);
        assert_eq!(
            reply.questions.first().map(|question| question.player),
            Some(2)
        );
        assert_eq!(
            reply.questions.first().map(|question| question.among.clone()),
            Some(vec![1, 3])
        );
        let answered = Game {
            answers: vec![GuestAnswer {
                player: 2,
                among: vec![1, 3],
                chosen: vec![3],
            }],
            ..game_snapshot
        };
        let call = Call {
            events: vec![EventById::lose_game(terms::PlayerId(Entity::from_bits(2)))],
            game: answered,
        };
        let input = postcard::to_allocvec(&call).unwrap();
        let reply: Reply =
            postcard::from_bytes(&game_and_events::<_>(&input, choose_defending_player)).unwrap();
        assert_eq!(reply.questions.len(), 0);
        assert_eq!(
            reply.outcome.actions,
            vec![Action::becomes(
                Entity::from_bits(3),
                terms::DefendingPlayer::ID,
                true,
            )]
        );
    }
}
