use bevy::prelude::Entity;

use crate::REVEALED_COMPANION;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::players;

pub fn push_companion_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    legal: &mut actions::LegalActions,
) {
    for entity in answers.rules.entities.iter() {
        let card: Entity = entity.id();
        let Ok(found) = answers.rules.entities.get(card) else {
            continue;
        };
        let revealed = found
            .get::<cards::Designations>()
            .is_some_and(|held| held.contains(REVEALED_COMPANION));
        if !revealed {
            continue;
        }
        let has_companion_ability = answers.rules.definitions.get(card).is_ok_and(|definition| {
            definition
                .special_action_for(magic_vocabulary::terms::KeywordId("702.139/companion"))
                .is_some()
        });
        if !has_companion_ability {
            continue;
        }
        let verdict = datalog::Solver::companion_legality(&answers.rules, card, viewer);
        legal.actions.push((actions::Action::Companion(card), verdict));
    }
}

// no test_usage necessary
