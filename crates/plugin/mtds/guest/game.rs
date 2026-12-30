use crate::Waiting;
use crate::basic::structs::{Call, Reply};
use crate::game::Game;
use crate::guest::Guest;
use magic_vocabulary::logic::Outcome;

pub fn game<F>(input: &[u8], mut rule: F) -> Vec<u8>
where
    F: FnMut(&Game) -> Result<Outcome, Waiting>,
{
    let call: Call = postcard::from_bytes(input).unwrap_or_default();
    let reply = match rule(&call.game) {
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
    use crate::basic::structs::{Call, GuestAnswer, Permanent, Reply};
    use crate::game::Game;
    use magic_vocabulary::CONTROLLER;
    use magic_vocabulary::logic::{Action, Outcome, PutObjects};
    use magic_vocabulary::prelude::{GRAVEYARD, LEGENDARY, OWNER, permanent, put};
    use magic_vocabulary::terms::{CardName, CardType, Supertype};

    use super::game;

    #[test]
    fn test_usage() {
        fn legend_rule(game: &Game) -> Result<Outcome, Waiting> {
            let copies = game
                .all(permanent() & LEGENDARY)
                .group_by(|a, b| a.name() == b.name() && a.controller() == b.controller());
            let kept = game.ask(&CONTROLLER.choose(1, &copies))?;
            Ok(put(copies.except(&kept)).into(GRAVEYARD.of(OWNER)))
        }

        let isamaru = |handle: u32| Permanent {
            handle,
            names: vec![CardName::from("Isamaru, Hound of Konda")],
            controller: 1,
            owner: 1,
            face_down: false,
            types: vec![CardType::Creature],
            supertypes: vec![Supertype::Legendary],
            subtypes: Vec::new(),
            colors: Vec::new(),
            keywords: Vec::new(),
            power: Some(2),
            toughness: Some(2),
        };
        let game_snapshot = Game {
            permanents: vec![isamaru(10), isamaru(11)],
            ..Game::default()
        };
        let call = Call {
            events: Vec::new(),
            game: game_snapshot.clone(),
        };
        let input = postcard::to_allocvec(&call).unwrap();
        let reply: Reply = postcard::from_bytes(&game::<_>(&input, legend_rule)).unwrap();
        assert_eq!(reply.questions.len(), 1);
        assert_eq!(
            reply.questions.first().map(|question| question.player),
            Some(1)
        );
        assert_eq!(
            reply.questions.first().map(|question| question.count),
            Some(1)
        );
        assert_eq!(
            reply.questions.first().map(|question| question.among.clone()),
            Some(vec![10, 11])
        );
        assert!(reply.outcome.is_empty());

        let answered = Game {
            answers: vec![GuestAnswer {
                player: 1,
                among: vec![10, 11],
                chosen: vec![10],
            }],
            ..game_snapshot
        };
        let call = Call {
            events: Vec::new(),
            game: answered,
        };
        let input = postcard::to_allocvec(&call).unwrap();
        let reply: Reply = postcard::from_bytes(&game::<_>(&input, legend_rule)).unwrap();
        assert_eq!(reply.questions.len(), 0);
        assert_eq!(
            reply.outcome.actions,
            vec![Action::Put {
                objects: PutObjects::Cards(vec![Entity::from_bits(11)]),
                zone: GRAVEYARD.of(OWNER),
            }]
        );
    }
}
