use std::collections::BTreeSet;

use frogmyr::Program;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::players;
use crate::rules;

pub fn compare_rule_sets<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    expected: Vec<Rule>,
    actual: Vec<Rule>,
) -> Result<(), legality::VerdictDifference> {
    let candidate = legality::DatalogLegality::candidate_for::<E>();
    let Some((card, holder)) = legality::DatalogLegality::event_refs::<E>() else {
        return Err(legality::VerdictDifference::NoEventArguments);
    };
    let mut shared = vec![candidate.clone()];
    let mut next_hold = 0;
    for restriction in legality::DatalogLegality::restrictions_for::<E>() {
        if !restriction.unwaivable {
            legality::DatalogLegality::waiver_rules(
                answers,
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
    legality::DatalogLegality::card_restriction_rules(
        answers,
        event,
        &candidate.head,
        &card,
        &holder,
        *E::ID,
        &mut shared,
        &mut next_hold,
    )?;
    let facts = legality::DatalogLegality::project_facts(answers, viewer);
    let derive =
        |given: Vec<Rule>| -> Result<BTreeSet<(Rel, Vec<Value>)>, legality::VerdictDifference> {
            let mut rules = shared.clone();
            rules.extend(legality::Ruleset::remap_fragment_rules(&given, next_hold));
            let derived = Program { rules }.canonical().evaluate(&facts)?;
            Ok(derived
                .iter()
                .filter(|(rel, _)| {
                    *rel == legality::DatalogLegality::VIOLATES
                        || *rel == legality::DatalogLegality::WAIVED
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
        Err(legality::VerdictDifference::Differs {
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
    use vocabulary::rules::traits::event::Event;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::legality_rules::r305_1_play::expected as expected_305_1;
    use crate::legality_rules::r305_2_land_plays::expected as expected_305_2;
    use crate::legality_rules::r305_3_own_turn::expected as expected_305_3;
    use crate::legality_rules::r508_1a_declare_attackers::expected;
    use crate::legality_rules::r509_1a_declare_blockers::expected as expected_blocker;
    use crate::mana;
    use crate::players;
    use crate::testing::AZUSA_LOST_BUT_SEEKING;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;
    use crate::testing::WIND_DRAKE;
    use crate::turns;

    use super::compare_rule_sets;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield_tapped([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Attack { attacker: *bears };
            let expected = expected();
            assert_eq!(
                compare_rule_sets(answers, &event, viewer, expected.clone(), expected.clone()),
                Ok(())
            );
            let without_untapped: Vec<_> = expected
                .iter()
                .filter(|rule| {
                    !rule.head.terms.contains(&Term::Val(Value::Sym(events::attack::UNTAPPED.card)))
                })
                .cloned()
                .collect();
            assert_eq!(without_untapped.len(), expected.len() - 1);
            let untapped_tuple = vec![
                Value::Sym(*events::Attack::ID),
                Value::Entity(bears.to_bits()),
                Value::Entity(viewer.to_bits()),
                Value::Sym(events::attack::UNTAPPED.card),
            ];
            let Err(legality::VerdictDifference::Differs {
                expected_only,
                actual_only,
            }) = compare_rule_sets(answers, &event, viewer, expected.clone(), without_untapped)
            else {
                panic!("removing the UNTAPPED violation must change the derived verdicts");
            };
            assert_eq!(actual_only, Vec::<(Rel, Vec<Value>)>::new());
            assert!(expected_only.contains(&(
                legality::DatalogLegality::VIOLATES,
                untapped_tuple.clone()
            )));
            let mut waived_instead = expected.clone();
            let untapped_rule = waived_instead
                .iter_mut()
                .find(|rule| {
                    rule.head.terms.contains(&Term::Val(Value::Sym(
                        events::attack::UNTAPPED.card,
                    )))
                })
                .unwrap();
            untapped_rule.head.rel = legality::DatalogLegality::WAIVED;
            untapped_rule.body.retain(|literal| {
                !matches!(literal, Literal::Neg(atom) if atom.rel == legality::DatalogLegality::WAIVED)
            });
            let Err(legality::VerdictDifference::Differs {
                expected_only,
                actual_only,
            }) = compare_rule_sets(answers, &event, viewer, expected, waived_instead)
            else {
                panic!("turning the UNTAPPED violation into a waiver must change the verdicts");
            };
            assert!(expected_only.contains(&(
                legality::DatalogLegality::VIOLATES,
                untapped_tuple.clone()
            )));
            assert!(actual_only.contains(&(legality::DatalogLegality::WAIVED, untapped_tuple)));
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
                };
                let candidate =
                    legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
                let (card, holder) =
                    legality::DatalogLegality::event_refs::<events::DeclareBlocker>().unwrap();
                let mut first = Vec::new();
                let mut first_hold = 0;
                assert!(
                    legality::DatalogLegality::registry_rules(
                        answers,
                        &event,
                        &candidate.head,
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
                    legality::DatalogLegality::registry_rules(
                        answers,
                        &event,
                        &candidate.head,
                        &card,
                        &holder,
                        &mut second,
                        &mut second_hold,
                    )
                    .unwrap()
                );
                let uses_base_hold = |rules: &[frogmyr::Rule]| {
                    rules.iter().any(|rule| {
                        rule.body.iter().any(|literal| match literal {
                            Literal::Pos(atom) | Literal::Neg(atom) => {
                                atom.rel == legality::DatalogLegality::holds_name(0)
                            }
                            Literal::Count { body, .. } => body
                                .iter()
                                .any(|atom| atom.rel == legality::DatalogLegality::holds_name(0)),
                            Literal::Cmp(..) => false,
                        })
                    })
                };
                assert!(
                    uses_base_hold(&first) && uses_base_hold(&second),
                    "both caller rule sets start at holds_0, colliding with the shared rules pre-fix"
                );
                assert_eq!(
                    compare_rule_sets(answers, &event, viewer, expected_blocker(), first.clone()),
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
                            events::declare_blocker::UNTAPPED.card,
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

    #[test]
    fn translated_play_legal_land_matches_the_hand_written_rules() -> TestResult {
        assert_eq!(
            {
                let mut expected = expected_305_1();
                expected.extend(expected_305_2());
                expected.extend(expected_305_3());
                expected.len()
            },
            9,
            "candidate plus one hand-written violates rule per Play restriction"
        );

        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *forest,
                player: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Play>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Play>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                translated.iter().filter(|rule| *rule.head.rel == "violates").count(),
                8,
                "one translated violates rule per Play restriction"
            );
            assert_eq!(
                compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    {
                        let mut expected = expected_305_1();
                        expected.extend(expected_305_2());
                        expected.extend(expected_305_3());
                        expected
                    },
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            let verdicts: Vec<_> = derived
                .iter()
                .filter(|(rel, _)| {
                    *rel == legality::DatalogLegality::VIOLATES
                        || *rel == legality::DatalogLegality::WAIVED
                })
                .map(|(rel, tuple)| (rel, tuple.to_vec()))
                .collect();
            assert!(
                !verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::PRIORITY.card),
                    ]
                )),
                "the player with priority passes PRIORITY"
            );
            assert!(
                !verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::LAND_PLAYS.card),
                    ]
                )),
                "the first land of the turn passes LAND_PLAYS"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_combat_and_stack_match_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.hand([LIGHTNING_BOLT, FOREST]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *forest,
                player: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Play>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Play>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    {
                        let mut expected = expected_305_1();
                        expected.extend(expected_305_2());
                        expected.extend(expected_305_3());
                        expected
                    },
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            let verdicts: Vec<_> = derived
                .iter()
                .filter(|(rel, _)| {
                    *rel == legality::DatalogLegality::VIOLATES
                        || *rel == legality::DatalogLegality::WAIVED
                })
                .map(|(rel, tuple)| (rel, tuple.to_vec()))
                .collect();
            assert!(
                verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::MAIN_PHASE.card),
                    ]
                )),
                "combat is not a main phase"
            );
            assert!(
                verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(forest.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::EMPTY_STACK.card),
                    ]
                )),
                "a spell on the stack empties nothing"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_opponents_turn_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([GRIZZLY_BEARS]), P2.hand([FOREST]).active()]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *bears,
                player: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Play>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Play>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    {
                        let mut expected = expected_305_1();
                        expected.extend(expected_305_2());
                        expected.extend(expected_305_3());
                        expected
                    },
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            let verdicts: Vec<_> = derived
                .iter()
                .filter(|(rel, _)| {
                    *rel == legality::DatalogLegality::VIOLATES
                        || *rel == legality::DatalogLegality::WAIVED
                })
                .map(|(rel, tuple)| (rel, tuple.to_vec()))
                .collect();
            for id in [
                events::play::OWN_TURN.card,
                events::play::PRIORITY.card,
                events::play::LAND_CARD.card,
            ] {
                assert!(
                    verdicts.contains(&(
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(bears.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(id),
                        ]
                    )),
                    "a non-land played without priority on the opponent's turn violates {id}"
                );
            }
        })
        .unwrap();
        let _ = p2;
        Ok(())
    }

    #[test]
    fn translated_play_opponents_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2.battlefield([FOREST])]);
        let [theirs] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *theirs,
                player: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Play>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Play>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    {
                        let mut expected = expected_305_1();
                        expected.extend(expected_305_2());
                        expected.extend(expected_305_3());
                        expected
                    },
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            let verdicts: Vec<_> = derived
                .iter()
                .filter(|(rel, _)| {
                    *rel == legality::DatalogLegality::VIOLATES
                        || *rel == legality::DatalogLegality::WAIVED
                })
                .map(|(rel, tuple)| (rel, tuple.to_vec()))
                .collect();
            for id in [events::play::FROM_HAND.card, events::play::OWNS.card] {
                assert!(
                    verdicts.contains(&(
                        legality::DatalogLegality::VIOLATES,
                        vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(theirs.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(id),
                        ]
                    )),
                    "an opponent's land is neither in hand nor owned ({id})"
                );
            }
            assert!(
                !verdicts.contains(&(
                    legality::DatalogLegality::VIOLATES,
                    vec![
                        Value::Sym(*events::Play::ID),
                        Value::Entity(theirs.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::play::LAND_CARD.card),
                    ]
                )),
                "an opponent's land is still a land"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_battlefield_land_matches_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([FOREST]), P2]);
        let [land] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *land,
                player: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Play>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Play>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    {
                        let mut expected = expected_305_1();
                        expected.extend(expected_305_2());
                        expected.extend(expected_305_3());
                        expected
                    },
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived
                    .iter()
                    .filter(|(rel, _)| *rel == legality::DatalogLegality::VIOLATES)
                    .map(|(_, tuple)| tuple.to_vec())
                    .any(|tuple| tuple
                        == vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(land.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::FROM_HAND.card),
                        ]),
                "a land on the battlefield is not in hand"
            );
            assert!(
                !derived
                    .iter()
                    .filter(|(rel, _)| *rel == legality::DatalogLegality::VIOLATES)
                    .map(|(_, tuple)| tuple.to_vec())
                    .any(|tuple| tuple
                        == vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(land.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::OWNS.card),
                        ]),
                "a land its player owns passes OWNS"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_second_land_uses_up_the_land_play() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST, FOREST]), P2]);
        let [first, second] = game.player(p1).cards_in(HAND).exactly::<2>(FOREST)?;
        game.play([p1.play_land(first)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *second,
                player: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Play>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Play>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    {
                        let mut expected = expected_305_1();
                        expected.extend(expected_305_2());
                        expected.extend(expected_305_3());
                        expected
                    },
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                derived
                    .iter()
                    .filter(|(rel, _)| *rel == legality::DatalogLegality::VIOLATES)
                    .map(|(_, tuple)| tuple.to_vec())
                    .any(|tuple| tuple
                        == vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(second.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::LAND_PLAYS.card),
                        ]),
                "the second land of the turn uses up the one land play"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_play_azusa_waives_the_third_land_play() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([AZUSA_LOST_BUT_SEEKING]).hand([FOREST, FOREST, FOREST]),
            P2,
        ]);
        let [first, second, third] = game.player(p1).cards_in(HAND).exactly::<3>(FOREST)?;
        game.play([p1.play_land(first)])?;
        game.play([p1.play_land(second)])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Play {
                card: *third,
                player: viewer,
            };
            let candidate = legality::DatalogLegality::candidate_for::<events::Play>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Play>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                compare_rule_sets(
                    answers,
                    &event,
                    viewer,
                    {
                        let mut expected = expected_305_1();
                        expected.extend(expected_305_2());
                        expected.extend(expected_305_3());
                        expected
                    },
                    translated
                ),
                Ok(())
            );
            let program = legality::DatalogLegality::build_program(answers, &event).unwrap();
            let derived = program
                .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))
                .unwrap();
            assert!(
                !derived
                    .iter()
                    .filter(|(rel, _)| *rel == legality::DatalogLegality::VIOLATES)
                    .map(|(_, tuple)| tuple.to_vec())
                    .any(|tuple| tuple
                        == vec![
                            Value::Sym(*events::Play::ID),
                            Value::Entity(third.to_bits()),
                            Value::Entity(p1.to_bits()),
                            Value::Sym(events::play::LAND_PLAYS.card),
                        ]),
                "Azusa's two additional land plays cover the third land"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn translated_attack_rules_match_the_hand_written_rules() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, FOREST, TEST_BATTLE_FERVOR])
                .battlefield_tapped([GRIZZLY_BEARS])
                .hand([GRIZZLY_BEARS, WALKING_CORPSE])
                .mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        let [first, second] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let tapped = if game.has::<cards::Tapped>(*first) {
            *first
        } else {
            *second
        };
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Attack { attacker: tapped };
            let expected_rules = expected();
            assert_eq!(
                expected_rules.len(),
                5,
                "candidate plus one hand-written violates rule per Attack restriction"
            );
            let candidate = legality::DatalogLegality::candidate_for::<events::Attack>();
            let (card, holder) = legality::DatalogLegality::event_refs::<events::Attack>().unwrap();
            let mut translated = Vec::new();
            let mut next_hold = 0;
            assert!(
                legality::DatalogLegality::registry_rules(
                    answers,
                    &event,
                    &candidate.head,
                    &card,
                    &holder,
                    &mut translated,
                    &mut next_hold,
                )
                .unwrap(),
                "Attack produces its violates rules by translating Restrictions"
            );
            assert_eq!(
                translated.iter().filter(|rule| *rule.head.rel == "violates").count(),
                4,
                "one translated violates rule per Attack restriction"
            );
            assert_eq!(
                compare_rule_sets(answers, &event, viewer, expected_rules, translated),
                Ok(())
            );
        })
        .unwrap();
        Ok(())
    }
}
