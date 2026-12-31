use crate::game::Game;
use magic_vocabulary::logic::Question;
use magic_vocabulary::terms;
use verdigris_plugin::PendingQuestion;
use verdigris_plugin::Waiting;

pub fn ask(game: &Game, question: &Question) -> Result<Vec<terms::Card>, Waiting> {
    let mut kept: Vec<terms::Card> = Vec::new();
    let mut missing = Vec::new();
    for group in &question.groups {
        let Some(first) = group.first() else {
            continue;
        };
        if group.len() == 1 {
            kept.push(first.clone());
            continue;
        }
        let controller = first.controller();
        let found = game.answers.iter().find(|answer| {
            answer.id == terms::ChoiceId("704.5j")
                && u64::from(answer.player) == controller.to_bits()
                && answer.among.len() == group.len()
                && answer.among.iter().all(|handle| {
                    group.iter().any(|card| card.entity.to_bits() == u64::from(*handle))
                })
        });
        match found {
            Some(answer) => {
                if let Some(card) = answer.chosen.first().and_then(|handle| {
                    group.iter().find(|card| card.entity.to_bits() == u64::from(*handle)).cloned()
                }) {
                    kept.push(card);
                }
            }
            None => missing.push(PendingQuestion {
                id: terms::ChoiceId("704.5j"),
                player: controller,
                count: question.count,
                among: group.iter().map(|card| card.entity).collect(),
            }),
        }
    }
    if missing.is_empty() {
        Ok(kept)
    } else {
        Err(Waiting { questions: missing })
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use verdigris_plugin::GuestAnswer;

    use crate::basic::structs::Permanent;
    use crate::game::Game;
    use magic_vocabulary::CONTROLLER;
    use magic_vocabulary::logic::Groups;
    use magic_vocabulary::prelude::{LEGENDARY, permanent};
    use magic_vocabulary::terms::{CardName, CardType, PlayerId, Supertype};

    use super::ask;

    #[test]
    fn test_usage() {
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
            world_since: None,
        };
        let mut game = Game {
            permanents: vec![isamaru(10), isamaru(11)],
            ..Game::default()
        };
        let copies = game.all(permanent() & LEGENDARY);
        assert_eq!(copies.len(), 2);
        let one_copy = copies.cards.first().cloned().expect("a copy");
        let question = CONTROLLER.choose(
            1,
            &Groups {
                groups: vec![copies.cards],
            },
        );
        let waiting = ask(&game, &question).unwrap_err();
        assert_eq!(waiting.questions.len(), 1);
        assert_eq!(
            waiting.questions.first().map(|pending| pending.count),
            Some(1)
        );
        game.answers.push(GuestAnswer {
            id: magic_vocabulary::terms::ChoiceId("704.5j"),
            player: 1,
            among: vec![10, 11],
            chosen: vec![10],
        });
        let kept = ask(&game, &question).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(
            kept.first().map(|card| card.entity),
            Some(Entity::from_bits(10))
        );
        let _ = PlayerId(Entity::from_bits(1));
        let single = ask(
            &game,
            &CONTROLLER.choose(
                1,
                &Groups {
                    groups: vec![vec![one_copy]],
                },
            ),
        )
        .unwrap();
        assert_eq!(
            single.len(),
            1,
            "a group of one asks nothing and keeps its card"
        );
    }
}
