use crate::actions;
use crate::datalog;
use crate::players;
use crate::zones;

pub fn push_suspend_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    legal: &mut actions::LegalActions,
) {
    let hand = answers.rules.zones.find(zones::ZoneName::Hand, Some(viewer));
    for entity in answers.rules.entities.iter() {
        let card = entity.id();
        let Ok(found) = answers.rules.entities.get(card) else {
            continue;
        };
        let in_hand = hand.is_some_and(|hand_zone| {
            found.get::<zones::InZone>().is_some_and(|in_zone| **in_zone == hand_zone)
        });
        if !in_hand {
            continue;
        }
        let has_suspend_ability = answers.rules.definitions.get(card).is_ok_and(|definition| {
            definition.special_action_for(vocabulary::terms::KeywordId("702.62a/suspend")).is_some()
        });
        if !has_suspend_ability {
            continue;
        }
        let verdict = datalog::Solver::suspend_legality(&answers.rules, card, viewer);
        legal.actions.push((actions::Action::Suspend(card), verdict));
    }
}

// no test_usage necessary
