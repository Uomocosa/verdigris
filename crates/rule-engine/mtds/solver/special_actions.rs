use crate::actions;
use crate::datalog;
use crate::players;
use crate::rules;
use crate::zones;
use magic_vocabulary::terms;

pub fn special_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
) -> Vec<(actions::Action, rules::Legality)> {
    type Special = (
        terms::KeywordId,
        fn(bevy::prelude::Entity) -> actions::Action,
        for<'a, 'b, 'c> fn(
            &'a rules::Rules<'b, 'c>,
            bevy::prelude::Entity,
            players::PlayerId,
        ) -> rules::Legality,
    );
    let mut listed = Vec::new();
    #[rustfmt::skip]
    let specials: [Special; 3] = [
        (terms::KeywordId("702.170a/plot"), actions::Action::Plot, datalog::Solver::plot_legality),
        (terms::KeywordId("702.143a/foretell"), actions::Action::Foretell, datalog::Solver::foretell_legality),
        (terms::KeywordId("702.62a/suspend"), actions::Action::Suspend, datalog::Solver::suspend_legality),
    ];
    for (keyword, action, legality) in specials {
        for entity in answers.rules.entities.iter() {
            let card = entity.id();
            let Ok(found) = answers.rules.entities.get(card) else {
                continue;
            };
            let Ok(definition) = answers.rules.definitions.get(card) else {
                continue;
            };
            let Some(special) = definition.special_action_for(keyword) else {
                continue;
            };
            let in_written_zone = special.functions_in.is_none_or(|zone| {
                answers.rules.zones.find(zone, Some(viewer)).is_some_and(|zone_entity| {
                    found.get::<zones::InZone>().is_some_and(|in_zone| **in_zone == zone_entity)
                })
            });
            if !in_written_zone {
                continue;
            }
            listed.push((action(card), legality(&answers.rules, card, viewer)));
        }
    }
    listed
}

// no test_usage necessary
