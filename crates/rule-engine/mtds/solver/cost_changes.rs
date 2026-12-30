use bevy::prelude::Entity;
use frogmyr::Program;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn cost_changes(
    answers: &datalog::Answers,
    spell: Entity,
) -> Result<Vec<(Entity, usize, u32)>, datalog::TranslationError> {
    let context = events::AbilityContext {
        spell_or_ability: spell,
    };
    let viewer = match answers.rules.resolve(rules::ArgRef::from(rules::YOU), &context) {
        Some(rules::ArgValue::Player(player)) => Some(player),
        Some(rules::ArgValue::Entity(entity)) => Some(players::PlayerId(entity)),
        _ => answers.rules.players_in_game(rules::Players::All, None).into_iter().next(),
    };
    let Some(viewer) = viewer else {
        return Ok(Vec::new());
    };
    let mut compiled = Vec::new();
    for entity in answers.rules.entities.iter() {
        let id = entity.id();
        if answers.rules.definitions.get(id).is_err() {
            continue;
        }
        compiled.extend(datalog::Solver::compile_card_cost_changes(
            &answers.rules,
            id,
        )?);
    }
    compiled.extend(datalog::Ruleset::considered_rules());
    let program = Program { rules: compiled }.canonical();
    let facts = datalog::Solver::project_facts_for_program(answers, viewer, &program)?;
    let derived = program.evaluate(&facts)?;
    let mut found = Vec::new();
    for row in derived.matching(
        &datalog::Solver::COST_CHANGE,
        &[
            Term::Val(Value::Entity(spell.to_bits())),
            Term::Var("Src"),
            Term::Var("Ord"),
            Term::Var("Times"),
        ],
    ) {
        let (Some(Value::Entity(source)), Some(Value::Int(ordinal)), Some(Value::Int(times))) =
            (row.get(1), row.get(2), row.get(3))
        else {
            continue;
        };
        let (Ok(ordinal), Ok(times)) = (usize::try_from(*ordinal), u32::try_from(*times)) else {
            continue;
        };
        found.push((Entity::from_bits(*source), ordinal, times));
    }
    found.sort();
    found.dedup();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cost;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::cost_changes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let [thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.read_rules(|answers, _legal| {
            let found = cost_changes(answers, *bolt_on_stack).unwrap();
            assert_eq!(found, vec![(*thalia, 0, 1)]);
            let rust_changes: Vec<rules::Change> = answers
                .rules
                .changes(*bolt_on_stack, rules::Target::event::<events::Cast>())
                .into_iter()
                .filter(|change| {
                    matches!(
                        change,
                        rules::Change::CostIncrease { .. } | rules::Change::CostReduction { .. }
                    )
                })
                .collect();
            assert_eq!(rust_changes.len(), 1);
            for (source, ordinal, _times) in &found {
                let entries = datalog::Solver::ordered_cost_changes(
                    &answers.rules.characteristics(*source, false),
                );
                let change = match &entries[*ordinal] {
                    effects::Modification::Continuous(continuous) => {
                        match &continuous.modification {
                            effects::Modification::Rule(rule) => rule.change.clone(),
                            other => panic!("continuous cost change is not a rule: {other:?}"),
                        }
                    }
                    effects::Modification::Rule(rule) => rule.change.clone(),
                    other => panic!("cost change entry is not a rule change: {other:?}"),
                };
                assert!(
                    rust_changes.contains(&change),
                    "datalog change {change:?} from {source:?} is in the Rust changes"
                );
                assert_eq!(
                    change,
                    rules::Change::CostIncrease {
                        amount: magic_vocabulary::terms::CostAmount::from(cost![1]),
                    }
                );
            }
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn a_creature_spell_has_no_cost_changes() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears)])?;
        let [bears_on_stack] = game.stack().exactly::<1>(GRIZZLY_BEARS)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(cost_changes(answers, *bears_on_stack).unwrap(), Vec::new());
            assert!(
                !answers
                    .rules
                    .changes(*bears_on_stack, rules::Target::event::<events::Cast>())
                    .into_iter()
                    .any(|change| matches!(
                        change,
                        rules::Change::CostIncrease { .. } | rules::Change::CostReduction { .. }
                    )),
                "the Rust path also finds no cost change for a creature spell"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn affinity_counts_only_artifacts_the_caster_controls() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]).mana_pool(mana![4]),
            P2.battlefield([ORNITHOPTER]),
        ]);
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.play([p1.cast(frogmite)])?;
        let [frogmite_on_stack] = game.stack().exactly::<1>(FROGMITE)?;
        game.read_rules(|answers, _legal| {
            let found = cost_changes(answers, *frogmite_on_stack).unwrap();
            assert_eq!(
                found,
                vec![(*frogmite_on_stack, 0, 2)],
                "two controlled Ornithopters count, the opponent's does not"
            );
            let rust_changes: Vec<rules::Change> = answers
                .rules
                .changes(*frogmite_on_stack, rules::Target::event::<events::Cast>())
                .into_iter()
                .filter(|change| {
                    matches!(
                        change,
                        rules::Change::CostIncrease { .. } | rules::Change::CostReduction { .. }
                    )
                })
                .collect();
            assert_eq!(rust_changes.len(), 1);
            assert!(matches!(
                &rust_changes[0],
                rules::Change::CostReduction {
                    amount: magic_vocabulary::terms::CostAmount {
                        per: Some(magic_vocabulary::terms::Count::Matching(_)),
                        ..
                    },
                }
            ));
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn affinity_with_no_artifacts_produces_no_row() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FROGMITE]).mana_pool(mana![4]), P2]);
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.play([p1.cast(frogmite)])?;
        let [frogmite_on_stack] = game.stack().exactly::<1>(FROGMITE)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(
                cost_changes(answers, *frogmite_on_stack).unwrap(),
                Vec::new(),
                "frogmyr Count yields no row for zero matches, so a zero reduction is absent"
            );
            assert_eq!(
                answers
                    .rules
                    .changes(*frogmite_on_stack, rules::Target::event::<events::Cast>())
                    .into_iter()
                    .filter(|change| matches!(change, rules::Change::CostReduction { .. }))
                    .count(),
                1,
                "the Rust path still lists the reduction definition; only its count is zero"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn origin_zone_pattern_applies_only_from_that_zone() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([TEST_GRAVEYARD_COST]).graveyard([THINK_TWICE]).mana_pool(mana![3, U]),
            P2,
        ]);
        let [toll] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_GRAVEYARD_COST)?;
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.play([p1.cast_in_form(
            think_twice,
            magic_vocabulary::terms::CastForm::Alternative(
                magic_vocabulary::terms::KeywordId("702.34a/flashback"),
                0,
            ),
        )])?;
        let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        game.read_rules(|answers, _legal| {
            let increases: Vec<rules::Change> = answers
                .rules
                .changes(*on_stack, rules::Target::event::<events::Cast>())
                .into_iter()
                .filter(|change| matches!(change, rules::Change::CostIncrease { .. }))
                .collect();
            assert_eq!(
                increases,
                vec![rules::Change::CostIncrease {
                    amount: magic_vocabulary::terms::CostAmount::from(cost![1]),
                }],
                "cast from the graveyard is inside the origin pattern"
            );
            assert_eq!(
                cost_changes(answers, *on_stack).unwrap(),
                vec![(*toll, 0, 1)],
                "datalog cost change matches the Rust origin-gated increase"
            );
        })
        .unwrap();

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([TEST_GRAVEYARD_COST]).hand([THINK_TWICE]).mana_pool(mana![1, U]),
            P2,
        ]);
        let [think_twice] = game.player(p1).cards_in(HAND).exactly::<1>(THINK_TWICE)?;
        game.play([p1.cast(think_twice)])?;
        let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(
                answers
                    .rules
                    .changes(*on_stack, rules::Target::event::<events::Cast>())
                    .into_iter()
                    .filter(|change| matches!(change, rules::Change::CostIncrease { .. }))
                    .count(),
                0,
                "cast from hand is outside the origin pattern"
            );
            assert_eq!(
                cost_changes(answers, *on_stack).unwrap(),
                Vec::new(),
                "datalog gives no row when the cast origin does not match"
            );
        })
        .unwrap();
        Ok(())
    }
}
