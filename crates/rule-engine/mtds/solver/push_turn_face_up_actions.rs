use crate::actions;
use crate::cards;
use crate::datalog;
use crate::players;
use crate::zones;

pub fn push_turn_face_up_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    legal: &mut actions::LegalActions,
) {
    for entity in answers.rules.entities.iter() {
        let permanent = entity.id();
        let Ok(found) = answers.rules.entities.get(permanent) else {
            continue;
        };
        if found.get::<cards::FaceDown>().is_none() {
            continue;
        }
        if found.get::<cards::Controller>().is_none_or(|controller| **controller != viewer) {
            continue;
        }
        let on_battlefield = found.get::<zones::InZone>().is_some_and(|in_zone| {
            answers.rules.zones.contains(zones::ZoneName::Battlefield, **in_zone)
        });
        if !on_battlefield {
            continue;
        }
        let has_morph_cost = answers
            .rules
            .definitions
            .get(permanent)
            .is_ok_and(|definition| !definition.face_down_abilities().is_empty());
        if !has_morph_cost {
            continue;
        }
        let verdict = datalog::Solver::turn_face_up_legality(&answers.rules, permanent, viewer);
        legal.actions.push((actions::Action::TurnFaceUp(permanent), verdict));
    }
}

// no test_usage necessary
