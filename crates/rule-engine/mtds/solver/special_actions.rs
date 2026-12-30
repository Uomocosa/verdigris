use crate::actions;
use crate::datalog;
use crate::players;
use crate::rules;
use crate::zones;
use vocabulary::terms;

pub fn special_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
) -> Vec<(actions::Action, rules::Legality)> {
    let mut listed = Vec::new();
    for keyword in [
        terms::KeywordId("702.170a/plot"),
        terms::KeywordId("702.143a/foretell"),
        terms::KeywordId("702.62a/suspend"),
    ] {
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
            let (action, verdict) = match *keyword {
                "702.170a/plot" => (
                    actions::Action::Plot(card),
                    datalog::Solver::plot_legality(&answers.rules, card, viewer),
                ),
                "702.143a/foretell" => (
                    actions::Action::Foretell(card),
                    datalog::Solver::foretell_legality(&answers.rules, card, viewer),
                ),
                _ => (
                    actions::Action::Suspend(card),
                    datalog::Solver::suspend_legality(&answers.rules, card, viewer),
                ),
            };
            listed.push((action, verdict));
        }
    }
    listed
}

// no test_usage necessary
