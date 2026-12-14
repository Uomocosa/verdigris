use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::events;
use crate::legality;
use crate::rules;

pub fn cost_change_count_branches(
    answers: &rules::Rules,
    change: &rules::Change,
    source: Entity,
) -> Result<Option<Vec<Vec<Atom>>>, legality::TranslationError> {
    let per = match change {
        rules::Change::CostIncrease { amount } | rules::Change::CostReduction { amount } => {
            &amount.per
        }
        _ => return Ok(None),
    };
    let mut per_branches: Vec<Vec<Atom>> = Vec::new();
    match per {
        Some(rules::Count::Matching(per_filter)) => {
            let untranslatable = (**per_filter).clone();
            let context = events::AbilityContext {
                spell_or_ability: source,
            };
            for branch in
                legality::DatalogLegality::translate_pick_filter(answers, per_filter, context)?
            {
                let mut substitutions: Vec<(&'static str, Value)> = Vec::new();
                for literal in &branch {
                    match literal {
                        Literal::Pos(_) => {}
                        Literal::Cmp(Term::Var(name), CmpOp::Eq, Term::Val(value))
                        | Literal::Cmp(Term::Val(value), CmpOp::Eq, Term::Var(name)) => {
                            substitutions.push((*name, *value));
                        }
                        _ => {
                            return Err(legality::TranslationError::Untranslatable(untranslatable));
                        }
                    }
                }
                let mut atoms = Vec::new();
                for literal in branch {
                    let Literal::Pos(atom) = literal else {
                        continue;
                    };
                    let mut terms = Vec::new();
                    for term in atom.terms {
                        match term {
                            Term::Val(value) => terms.push(Term::Val(value)),
                            Term::Var(name) => {
                                if let Some((_, value)) =
                                    substitutions.iter().find(|(bound, _)| *bound == name)
                                {
                                    terms.push(Term::Val(*value));
                                } else {
                                    let renamed = match name {
                                        "C" => "K",
                                        "T" => "KT",
                                        "W" => "KW",
                                        "N" => "KN",
                                        "P" => "KP",
                                        _ => {
                                            return Err(
                                                legality::TranslationError::Untranslatable(
                                                    untranslatable,
                                                ),
                                            );
                                        }
                                    };
                                    terms.push(Term::Var(renamed));
                                }
                            }
                        }
                    }
                    atoms.push(Atom {
                        rel: atom.rel,
                        terms,
                    });
                }
                per_branches.push(atoms);
            }
            Ok(Some(per_branches))
        }
        Some(rules::Count::Arg(id)) => Err(legality::TranslationError::Untranslatable(
            rules::Condition::Count(*id, rules::Comparison::OrMore(1)),
        )),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cost;
    use crate::effects;
    use crate::legality;
    use crate::rules;
    use crate::testing::*;

    use super::cost_change_count_branches;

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
            let thalia_definition = answers.definitions.get(*thalia).unwrap();
            let thalia_changes = legality::DatalogLegality::ordered_cost_changes(thalia_definition);
            let effects::Modification::Continuous(continuous) = &thalia_changes[0] else {
                panic!("Thalia's cost change is a continuous ability");
            };
            let effects::Modification::Rule(thalia_rule) = &continuous.modification else {
                panic!("Thalia's continuous ability is a rule change");
            };
            assert_eq!(
                cost_change_count_branches(answers, &thalia_rule.change, *thalia).unwrap(),
                None,
                "a cost increase counts nothing"
            );
            let frogmite_definition = answers.definitions.get(*frogmite).unwrap();
            let frogmite_changes =
                legality::DatalogLegality::ordered_cost_changes(frogmite_definition);
            let effects::Modification::Rule(frogmite_rule) = &frogmite_changes[0] else {
                panic!("Frogmite's affinity is a rule change");
            };
            let branches =
                cost_change_count_branches(answers, &frogmite_rule.change, *frogmite).unwrap();
            let branches = branches.expect("affinity counts matching artifacts");
            assert_eq!(branches.len(), 2);
            assert!(branches.iter().all(|branch| !branch.is_empty()));
            let counted_increase = rules::Change::CostIncrease {
                amount: vocabulary::terms::CostAmount {
                    mana: cost![1],
                    per: Some(vocabulary::terms::Count::Matching(
                        vocabulary::card_text::artifact()
                            & vocabulary::card_text::controlled_by(vocabulary::logic::Players::You),
                    )),
                },
            };
            let increase_branches =
                cost_change_count_branches(answers, &counted_increase, *frogmite).unwrap();
            let increase_branches =
                increase_branches.expect("an increase counts matching objects too");
            assert!(
                !increase_branches.is_empty()
                    && increase_branches.iter().all(|branch| !branch.is_empty()),
                "counted increase branches: {increase_branches:?}"
            );
        })
        .unwrap();
        Ok(())
    }
}
