use bevy::prelude::Entity;

use crate::FACE_DOWN_CONSPIRACY;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::players;

pub fn push_turn_conspiracy_face_up_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    legal: &mut actions::LegalActions,
) {
    for entity in answers.rules.entities.iter() {
        let card: Entity = entity.id();
        let Ok(found) = answers.rules.entities.get(card) else {
            continue;
        };
        let face_down_conspiracy = found
            .get::<cards::Designations>()
            .is_some_and(|held| held.contains(FACE_DOWN_CONSPIRACY));
        if !face_down_conspiracy {
            continue;
        }
        let verdict =
            datalog::Solver::turn_conspiracy_face_up_legality(&answers.rules, card, viewer);
        legal.actions.push((actions::Action::TurnConspiracyFaceUp(card), verdict));
    }
}

// no test_usage necessary
