use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::effects;
use crate::events;
use crate::legality;
use crate::rules;
use crate::zones;

pub fn compile_card_cost_changes(
    answers: &rules::Rules,
    source: Entity,
) -> Result<Vec<Rule>, legality::TranslationError> {
    let Ok(definition) = answers.definitions.get(source) else {
        return Ok(Vec::new());
    };
    let entries = legality::DatalogLegality::ordered_cost_changes(definition);
    let mut compiled = Vec::new();
    for (ordinal, entry) in entries.iter().enumerate() {
        let (filter, rule_change) = match entry {
            effects::Modification::Continuous(continuous) => {
                let effects::Modification::Rule(rule) = &continuous.modification else {
                    continue;
                };
                if let Some(condition) = &continuous.as_long_as {
                    return Err(legality::TranslationError::Untranslatable(
                        condition.clone(),
                    ));
                }
                (Some(&continuous.filter), rule)
            }
            effects::Modification::Rule(rule) => (None, rule),
            _ => continue,
        };
        if rule_change.target != rules::Target::event::<events::Cast>() {
            continue;
        }
        let source_value = Value::Entity(source.to_bits());
        let ordinal_value = Value::Int(i64::try_from(ordinal).unwrap_or(i64::MAX));
        let prefix = match filter {
            Some(_) => vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::IN_ZONE,
                terms: vec![
                    Term::Val(source_value),
                    Term::Val(Value::Sym(legality::DatalogLegality::zone_name(
                        zones::ZoneName::Battlefield,
                    ))),
                    Term::Var("SrcOwner"),
                ],
            })],
            None => vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::ON_STACK,
                terms: vec![Term::Val(source_value)],
            })],
        };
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
    }
    Ok(compiled)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::legality;
    use crate::testing::*;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::compile_card_cost_changes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([FROGMITE]),
            P2,
        ]);
        let [thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let thalia_rules = compile_card_cost_changes(answers, *thalia).unwrap();
            assert_eq!(thalia_rules.len(), 1);
            assert_eq!(*thalia_rules[0].head.rel, "cost_change");
            assert_eq!(
                thalia_rules[0].head.terms,
                vec![
                    Term::Var("C"),
                    Term::Val(Value::Entity(thalia.to_bits())),
                    Term::Val(Value::Int(0)),
                    Term::Val(Value::Int(1)),
                ]
            );
            assert!(thalia_rules[0].body.iter().any(|literal| matches!(
                literal,
                Literal::Pos(atom) if *atom.rel == *legality::DatalogLegality::IN_ZONE
            )));
            let frogmite_rules = compile_card_cost_changes(answers, *frogmite).unwrap();
            assert_eq!(
                frogmite_rules.len(),
                2,
                "controlled-by-you splits into a player branch and a controller branch"
            );
            for rule in &frogmite_rules {
                assert_eq!(
                    rule.head.terms[0],
                    Term::Val(Value::Entity(frogmite.to_bits()))
                );
                assert_eq!(rule.head.terms[3], Term::Var("Times"));
                assert!(
                    rule.body.iter().any(|literal| matches!(literal, Literal::Count { .. })),
                    "affinity counts matching artifacts: {rule:?}"
                );
                assert!(rule.body.iter().any(|literal| matches!(
                    literal,
                    Literal::Pos(atom) if *atom.rel == *legality::DatalogLegality::ON_STACK
                )));
            }
        })
        .unwrap();
        Ok(())
    }
}
