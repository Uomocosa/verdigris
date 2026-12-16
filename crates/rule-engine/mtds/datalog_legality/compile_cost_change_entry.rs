use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::effects;
use crate::events;
use crate::legality;
use crate::rules;

pub fn compile_cost_change_entry(
    answers: &rules::Rules,
    source: Entity,
    ordinal: usize,
    entry: &effects::Modification,
) -> Result<Vec<Rule>, legality::TranslationError> {
    let (filter, rule_change) = match entry {
        effects::Modification::Continuous(continuous) => {
            let effects::Modification::Rule(rule) = &continuous.modification else {
                return Ok(Vec::new());
            };
            if let Some(condition) = &continuous.as_long_as {
                return Err(legality::TranslationError::Untranslatable(
                    condition.clone(),
                ));
            }
            (Some(&continuous.filter), rule)
        }
        effects::Modification::Rule(rule) => (None, rule),
        _ => return Ok(Vec::new()),
    };
    let cast_target = rules::Target::event::<events::Cast>();
    let cast_origin = match &rule_change.target {
        rules::Target::CostPattern(pattern) if pattern.events.covers(events::Cast::ID) => {
            pattern.from
        }
        rules::Target::CostPattern(_) => return Ok(Vec::new()),
        target if *target != cast_target => return Ok(Vec::new()),
        _ => None,
    };
    let source_value = Value::Entity(source.to_bits());
    let ordinal_value = Value::Int(i64::try_from(ordinal).unwrap_or(i64::MAX));
    let prefix = legality::DatalogLegality::cost_change_prefix(source_value, filter.is_some());
    let outer_bodies = match filter {
        Some(filter) => {
            let context = events::AbilityContext {
                spell_or_ability: source,
            };
            legality::DatalogLegality::translate_pick_filter(answers, filter, context)?
        }
        None => vec![Vec::new()],
    };
    let counted = legality::DatalogLegality::cost_change_count_branches(
        answers,
        &rule_change.change,
        source,
    )?;
    let (per_branches, has_per) =
        counted.map_or_else(|| (vec![Vec::new()], false), |branches| (branches, true));
    let mut compiled = Vec::new();
    for outer in outer_bodies {
        for per_atoms in &per_branches {
            let mut body = prefix.clone();
            body.extend(outer.clone());
            let times_term = if has_per {
                body.push(Literal::Count {
                    output: "Times",
                    body: per_atoms.clone(),
                });
                Term::Var("Times")
            } else {
                Term::Val(Value::Int(1))
            };
            let spell_term = if filter.is_some() {
                Term::Var("C")
            } else {
                Term::Val(source_value)
            };
            if let Some(origin) = cast_origin {
                body.extend(legality::DatalogLegality::cast_origin_literals(
                    spell_term, origin,
                ));
            }
            compiled.push(Rule {
                head: Atom {
                    rel: legality::DatalogLegality::COST_CHANGE,
                    terms: vec![
                        spell_term,
                        Term::Val(source_value),
                        Term::Val(ordinal_value),
                        times_term,
                    ],
                },
                body,
            });
        }
    }
    Ok(compiled)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::legality;
    use crate::testing::*;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::compile_cost_change_entry;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN, TEST_GRAVEYARD_COST]),
            P2,
        ]);
        let [thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [toll] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_GRAVEYARD_COST)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let thalia_definition = answers.definitions.get(*thalia).unwrap();
            let thalia_entries = legality::DatalogLegality::ordered_cost_changes(thalia_definition);
            let thalia_rules =
                compile_cost_change_entry(answers, *thalia, 0, &thalia_entries[0]).unwrap();
            assert_eq!(thalia_rules.len(), 1);
            assert_eq!(
                thalia_rules[0].head.terms,
                vec![
                    Term::Var("C"),
                    Term::Val(Value::Entity(thalia.to_bits())),
                    Term::Val(Value::Int(0)),
                    Term::Val(Value::Int(1)),
                ]
            );
            let toll_definition = answers.definitions.get(*toll).unwrap();
            let toll_entries = legality::DatalogLegality::ordered_cost_changes(toll_definition);
            let toll_rules =
                compile_cost_change_entry(answers, *toll, 0, &toll_entries[0]).unwrap();
            assert_eq!(toll_rules.len(), 1);
            assert!(
                toll_rules[0].body.iter().any(|literal| matches!(
                    literal,
                    frogmyr::Literal::Pos(atom)
                        if atom.rel == legality::DatalogLegality::CAST_FROM
                            && atom.terms
                                == vec![
                                    Term::Var("C"),
                                    Term::Val(Value::Sym(legality::DatalogLegality::zone_name(
                                        vocabulary::terms::ZoneName::Graveyard,
                                    ))),
                                ]
                )),
                "an origin-zone pattern compiles to a cast_from literal: {:?}",
                toll_rules[0].body
            );
        })
        .unwrap();
        Ok(())
    }
}
