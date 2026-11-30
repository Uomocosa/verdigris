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
    for restriction in E::restrictions() {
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
            rules.extend(given);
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
    use crate::legality_rules::r508_1a_declare_attackers::expected;
    use crate::mana;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;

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
