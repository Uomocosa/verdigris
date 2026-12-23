use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Rel;
use frogmyr::Value;
use vocabulary::logic::event::Event;
use vocabulary::terms;

use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::events;
use crate::rules;

use crate::datalog;

pub fn waive_untranslated_restrictions(
    answers: &rules::Rules,
    facts: &mut Facts,
    source: Entity,
    listed: &[Entity],
) {
    let (card, holder) = (events::BecomeTarget::X.arg, events::BecomeTarget::Y.arg);
    #[rustfmt::skip]
    let candidate = datalog::Solver::candidate_for::<events::BecomeTarget>().into_iter().next().map_or_else(|| frogmyr::Atom { rel: Rel("candidate"), terms: Vec::new() }, |rule| rule.head);
    let is_debug_enabled = bevy::log::tracing::enabled!(target: "verdigris::datalog::fallback", bevy::log::Level::DEBUG);
    let mut waived: Vec<&'static str> = Vec::new();
    let modifications = rules::ModificationsCache::new(answers);
    for target in listed {
        #[rustfmt::skip]
        let event = events::BecomeTarget { target: if answers.entities.get(*target).is_ok_and(|found| found.get::<terms::Player>().is_some()) { terms::ObjectOrPlayer::Player(terms::PlayerId(*target)) } else { terms::ObjectOrPlayer::Object(*target) }, targeted_by: source };
        for restriction in rules::Rules::base_restrictions::<events::BecomeTarget>() {
            if !restriction.unwaivable
                && datalog::Solver::untranslated_waiver(
                    answers,
                    &modifications,
                    &event,
                    restriction.id,
                    &card,
                    &holder,
                    &candidate,
                    None,
                )
                && facts.add(
                    datalog::Solver::WAIVED,
                    vec![
                        Value::Sym(*events::BecomeTarget::ID),
                        Value::Entity(target.to_bits()),
                        Value::Entity(source.to_bits()),
                        Value::Sym(restriction.id.card),
                    ],
                )
            {
                waived.push(restriction.id.card);
            }
        }
        for change in datalog::Solver::holder_changes(
            answers,
            &modifications,
            &event,
            rules::Target::event::<events::BecomeTarget>(),
        ) {
            if let rules::Change::Restrict { restriction, .. } = change
                && !restriction.unwaivable
                && datalog::Solver::untranslated_waiver(
                    answers,
                    &modifications,
                    &event,
                    restriction.id,
                    &card,
                    &holder,
                    &candidate,
                    None,
                )
                && facts.add(
                    datalog::Solver::WAIVED,
                    vec![
                        Value::Sym(*events::BecomeTarget::ID),
                        Value::Entity(target.to_bits()),
                        Value::Entity(source.to_bits()),
                        Value::Sym(restriction.id.card),
                    ],
                )
            {
                waived.push(restriction.id.card);
            }
        }
    }
    if is_debug_enabled && !waived.is_empty() {
        bevy::log::debug!(target: "verdigris::datalog::fallback", waived = waived.len(), ?waived, "Datalog legality fell back to the Rust evaluator for a pick");
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use frogmyr::Facts;
    use frogmyr::Term;

    use crate::datalog;
    use crate::rules;
    use crate::testing::*;

    use super::waive_untranslated_restrictions;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut facts = Facts::default();
                waive_untranslated_restrictions(
                    &answers,
                    &mut facts,
                    bevy::prelude::Entity::PLACEHOLDER,
                    &[],
                );
                assert!(
                    facts
                        .matching(
                            &datalog::Solver::WAIVED,
                            &[
                                Term::Var("EVENT"),
                                Term::Var("TARGET"),
                                Term::Var("SOURCE"),
                                Term::Var("RESTRICTION"),
                            ],
                        )
                        .is_empty(),
                    "with no listed candidates nothing is waived"
                );
            })
            .unwrap();
    }
}
