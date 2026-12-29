use std::collections::BTreeSet;

use frogmyr::Facts;
use frogmyr::Program;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Value;
use vocabulary::datalog::constants::EVENT_ARG;

use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::players;
use crate::rules;

pub fn compare_rule_sets<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
    expected: Vec<Rule>,
    actual: Vec<Rule>,
) -> Result<(), datalog::VerdictDifference> {
    let Some(candidate) = datalog::Solver::candidate_for::<E>().into_iter().next() else {
        return Err(datalog::VerdictDifference::NoEventArguments);
    };
    let (card, holder) = (E::X.arg, E::Y.arg);
    let mut shared = vec![candidate.clone()];
    shared.extend(datalog::Ruleset::considered_rules());
    let mut next_hold = 0;
    for restriction in rules::Rules::base_restrictions::<E>() {
        if !restriction.unwaivable {
            datalog::Solver::waiver_rules(
                &rules::ModificationsCache::new(&answers.rules),
                event,
                restriction.id,
                &candidate.head,
                &card,
                &holder,
                *E::ID,
                &mut shared,
                &mut next_hold,
            )?;
        }
    }
    datalog::Solver::card_restriction_rules(
        &answers.rules,
        &rules::ModificationsCache::new(&answers.rules),
        event,
        &candidate.head,
        &card,
        &holder,
        *E::ID,
        &mut shared,
        &mut next_hold,
    )?;
    let projected = datalog::Solver::project_facts(answers, viewer);
    let extend = |facts: Facts| -> Option<Facts> {
        let in_game = answers.rules.players_in_game(rules::Players::All, Some(viewer));
        if !in_game.contains(&viewer) {
            return None;
        }
        let visible = datalog::Solver::visible_entities(&answers.rules, viewer);
        let mut extended = facts;
        for id in E::args() {
            let Some(argument) = event.arg(*id) else {
                continue;
            };
            let value = match argument {
                found @ (rules::ArgValue::Entity(_) | rules::ArgValue::ObjectOrPlayer(_)) => {
                    let entity = found.entity()?;
                    if !visible.contains(&entity) && answers.rules.zones.get(entity).is_err() {
                        return None;
                    }
                    Value::Entity(entity.to_bits())
                }
                rules::ArgValue::Player(found) => {
                    if !in_game.contains(&found) {
                        return None;
                    }
                    Value::Entity(found.to_bits())
                }
                rules::ArgValue::Amount(found) => Value::Int(i64::from(found)),
                rules::ArgValue::Event(found) => Value::Sym(*found),
                rules::ArgValue::Counter(found) => Value::Sym(*found),
                rules::ArgValue::Entities(_) => return None,
            };
            let _ = extended.add(EVENT_ARG, vec![Value::Sym(**id), value]);
        }
        Some(extended)
    };
    let facts = extend(projected.clone()).unwrap_or(projected);
    let derive =
        |given: Vec<Rule>| -> Result<BTreeSet<(Rel, Vec<Value>)>, datalog::VerdictDifference> {
            let mut program_rules = shared.clone();
            program_rules.extend(datalog::Ruleset::remap_fragment_rules(&given, next_hold));
            let derived = Program {
                rules: program_rules,
            }
            .canonical()
            .evaluate(&facts)?;
            Ok(derived
                .iter()
                .filter(|(rel, _)| {
                    *rel == datalog::Solver::VIOLATES || *rel == datalog::Solver::WAIVED
                })
                .map(|(rel, tuple)| (rel, tuple.to_vec()))
                .collect())
        };
    let expected_verdict = derive(expected)?;
    let actual_verdict = derive(actual)?;
    let expected_only: Vec<(Rel, Vec<Value>)> =
        expected_verdict.difference(&actual_verdict).cloned().collect();
    let actual_only: Vec<(Rel, Vec<Value>)> =
        actual_verdict.difference(&expected_verdict).cloned().collect();
    if expected_only.is_empty() && actual_only.is_empty() {
        Ok(())
    } else {
        Err(datalog::VerdictDifference::Differs {
            expected_only,
            actual_only,
        })
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::RESOLUTION_CAUSE;
    use crate::datalog;
    use crate::datalog::relations::*;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::datalog::translate_restrictions::translate_restrictions;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;

    use super::compare_rule_sets;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield_tapped([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Attack {
                attacker: *bears,
                player: viewer,
            };
            let expected = translate_restrictions(
                &rules::Rules::base_restrictions::<events::Attack>(),
                *events::Attack::ID,
            );
            assert_eq!(
                compare_rule_sets(answers, &event, viewer, expected.clone(), expected.clone()),
                Ok(())
            );
            let without_untapped: Vec<_> = expected
                .iter()
                .filter(|rule| {
                    !rule.head.terms.contains(&Term::Val(Value::Sym(events::attack::TAPPED.card)))
                })
                .cloned()
                .collect();
            assert_eq!(without_untapped.len(), expected.len() - 1);
            let untapped_tuple = vec![
                Value::Sym(*events::Attack::ID),
                Value::Entity(bears.to_bits()),
                Value::Entity(viewer.to_bits()),
                Value::Sym(events::attack::TAPPED.card),
            ];
            let Err(datalog::VerdictDifference::Differs {
                expected_only,
                actual_only,
            }) = compare_rule_sets(answers, &event, viewer, expected.clone(), without_untapped)
            else {
                panic!("removing the UNTAPPED violation must change the derived verdicts");
            };
            assert_eq!(actual_only, Vec::<(Rel, Vec<Value>)>::new());
            assert!(expected_only.contains(&(datalog::Solver::VIOLATES, untapped_tuple.clone())));
            let mut waived_instead = expected.clone();
            let untapped_rule = waived_instead
                .iter_mut()
                .find(|rule| {
                    rule.head.terms.contains(&Term::Val(Value::Sym(events::attack::TAPPED.card)))
                })
                .unwrap();
            untapped_rule.head.rel = datalog::Solver::WAIVED;
            untapped_rule.body.retain(|literal| {
                !matches!(literal, Literal::Neg(atom) if atom.rel == datalog::Solver::WAIVED)
            });
            let Err(datalog::VerdictDifference::Differs {
                expected_only,
                actual_only,
            }) = compare_rule_sets(answers, &event, viewer, expected, waived_instead)
            else {
                panic!("turning the UNTAPPED violation into a waiver must change the verdicts");
            };
            assert!(expected_only.contains(&(datalog::Solver::VIOLATES, untapped_tuple.clone())));
            assert!(actual_only.contains(&(datalog::Solver::WAIVED, untapped_tuple)));

            let deal = |amount| events::DealDamage {
                source: *bears,
                recipient: *bears,
                amount,
                cause: RESOLUTION_CAUSE,
            };
            let zero = frogmyr::rules![
                violates(events::DealDamage::ID, X, Y, events::deal_damage::ZERO_DAMAGE)
                    <- candidate(events::DealDamage::ID, X, Y), event_arg(amount, A), A == 0;
            ];
            let zero_tuple = vec![
                Value::Sym(*events::DealDamage::ID),
                Value::Entity(bears.to_bits()),
                Value::Entity(bears.to_bits()),
                Value::Sym(events::deal_damage::ZERO_DAMAGE.card),
            ];
            let Err(datalog::VerdictDifference::Differs {
                expected_only,
                actual_only,
            }) = compare_rule_sets(answers, &deal(0), viewer, zero.clone(), Vec::new())
            else {
                panic!("a 0-damage event must violate 120.8, so the value must bind");
            };
            assert!(expected_only.contains(&(datalog::Solver::VIOLATES, zero_tuple)));
            assert_eq!(actual_only, Vec::<(Rel, Vec<Value>)>::new());
            assert_eq!(
                compare_rule_sets(answers, &deal(2), viewer, zero, Vec::new()),
                Ok(()),
                "2 damage satisfies 120.8"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn caller_rules_starting_at_holds_0_stay_apart_from_shared_holds() -> TestResult {
        let (mut blocker_game, [q1, q2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [drake] = blocker_game.player(q1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = blocker_game.player(q2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        blocker_game.pass_priority()?;
        blocker_game
            .read_rules(|answers, _legal| {
                let viewer = players::PlayerId(*q2);
                let event = events::DeclareBlocker {
                    blocker: *bears,
                    attacker: *drake,
                    player: viewer,
                };
                let candidate =
                    datalog::Solver::candidate_for::<events::DeclareBlocker>()[0].head.clone();
                let (card, holder) = (
                    events::DeclareBlocker::X.arg,
                    events::DeclareBlocker::Y.arg,
                );
                let mut first = Vec::new();
                let mut first_hold = 0;
                assert!(
                    datalog::Solver::registry_rules(&rules::ModificationsCache::new(&answers.rules),
                        &event,
                        &candidate,
                        &card,
                        &holder,
                        &mut first,
                        &mut first_hold,
                    )
                    .unwrap()
                );
                let mut second = Vec::new();
                let mut second_hold = 0;
                assert!(
                    datalog::Solver::registry_rules(&rules::ModificationsCache::new(&answers.rules),
                        &event,
                        &candidate,
                        &card,
                        &holder,
                        &mut second,
                        &mut second_hold,
                    )
                    .unwrap()
                );
                let uses_base_hold = |rule_set: &[frogmyr::Rule]| {
                    rule_set.iter().any(|rule| {
                        rule.body.iter().any(|literal| match literal {
                            Literal::Pos(atom) | Literal::Neg(atom) => {
                                atom.rel == datalog::Solver::holds_name(0)
                            }
                            Literal::Count { body, .. } => body
                                .iter()
                                .any(|atom| atom.rel == datalog::Solver::holds_name(0)),
                            Literal::Cmp(..) => false,
                        })
                    })
                };
                assert!(
                    uses_base_hold(&first) && uses_base_hold(&second),
                    "both caller rule sets start at holds_0, colliding with the shared rules pre-fix"
                );
                assert_eq!(
                    compare_rule_sets(answers,
                        &event,
                        viewer,
                        translate_restrictions(
                            &rules::Rules::base_restrictions::<events::DeclareBlocker>(),
                            *events::DeclareBlocker::ID,
                        ),
                        first.clone(),
                    ),
                    Ok(())
                );
                assert_eq!(
                    compare_rule_sets(answers, &event, viewer, first.clone(), second),
                    Ok(())
                );
                let without_untapped: Vec<_> = first
                    .iter()
                    .filter(|rule| {
                        !rule.head.terms.contains(&Term::Val(Value::Sym(
                            events::declare_blocker::TAPPED.card,
                        )))
                    })
                    .cloned()
                    .collect();
                assert_eq!(without_untapped.len(), first.len() - 1);
                assert!(
                    compare_rule_sets(answers, &event, viewer, first, without_untapped).is_err(),
                    "dropping a caller violates rule must still change the derived verdicts"
                );
            })
            .unwrap();
        Ok(())
    }
}
