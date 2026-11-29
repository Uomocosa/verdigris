use crate::effects;
use crate::events;
use crate::legality;
use crate::rules;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

pub fn translate_pick_filter(
    answers: &rules::Rules,
    filter: &effects::Filter,
    context: events::AbilityContext,
) -> Result<Vec<Vec<Literal>>, legality::TranslationError> {
    fn recursion(
        answers: &rules::Rules,
        condition: &rules::Condition,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<Literal>>, legality::TranslationError> {
        let ground = |reference: &rules::ArgRef| match answers.resolve(*reference, &context) {
            Some(rules::ArgValue::Entity(found)) => Some(found),
            Some(rules::ArgValue::Player(player)) => Some(*player),
            _ => None,
        };
        match condition {
            rules::Condition::All(children) => {
                let mut bodies = vec![Vec::new()];
                for child in children {
                    let mut grown = Vec::new();
                    for prefix in &bodies {
                        for suffix in recursion(answers, child, context)? {
                            let mut joined = prefix.clone();
                            joined.extend(suffix);
                            grown.push(joined);
                        }
                    }
                    bodies = grown;
                }
                Ok(bodies)
            }
            rules::Condition::Any(children) => {
                let mut bodies = Vec::new();
                for child in children {
                    bodies.extend(recursion(answers, child, context)?);
                }
                Ok(bodies)
            }
            rules::Condition::Not(inner) => {
                if let rules::Condition::Is(reference) = inner.as_ref() {
                    ground(reference).map_or_else(
                        || Ok(vec![Vec::new()]),
                        |entity| {
                            Ok(vec![vec![Literal::Cmp(
                                Term::Var("C"),
                                CmpOp::Ne,
                                Term::Val(Value::Entity(entity.to_bits())),
                            )]])
                        },
                    )
                } else {
                    let Some(single) =
                        legality::DatalogLegality::translate_subject_condition(inner, None, "C")?
                    else {
                        return Err(legality::TranslationError::Untranslatable(
                            condition.clone(),
                        ));
                    };
                    let [Literal::Pos(atom)] = single.as_slice() else {
                        return Err(legality::TranslationError::Untranslatable(
                            condition.clone(),
                        ));
                    };
                    Ok(vec![vec![Literal::Neg(atom.clone())]])
                }
            }
            rules::Condition::Is(reference) => ground(reference).map_or_else(
                || Ok(Vec::new()),
                |entity| {
                    Ok(vec![vec![Literal::Cmp(
                        Term::Var("C"),
                        CmpOp::Eq,
                        Term::Val(Value::Entity(entity.to_bits())),
                    )]])
                },
            ),
            rules::Condition::True => Ok(vec![Vec::new()]),
            _ => Ok(vec![
                legality::DatalogLegality::translate_subject_condition(condition, None, "C")?
                    .map_or_else(
                        || {
                            Err(legality::TranslationError::Untranslatable(
                                condition.clone(),
                            ))
                        },
                        Ok,
                    )?,
            ]),
        }
    }
    recursion(answers, filter, context)
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::effects;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use crate::testing::*;
    use bevy::prelude::Entity;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::translate_pick_filter;

    #[test]
    fn test_usage() {
        let (mut game, _) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_filter(answers, &effects::creature(), context),
                Ok(vec![vec![
                    Literal::Pos(Atom {
                        rel: legality::DatalogLegality::HAS,
                        terms: vec![
                            Term::Var("C"),
                            Term::Val(Value::Sym(legality::DatalogLegality::ON_BATTLEFIELD)),
                        ],
                    }),
                    Literal::Pos(Atom {
                        rel: legality::DatalogLegality::CARD_TYPE,
                        terms: vec![
                            Term::Var("C"),
                            Term::Val(Value::Sym(legality::DatalogLegality::card_type_name(
                                cards::CardType::Creature
                            ))),
                        ],
                    }),
                ]])
            );
            assert_eq!(
                translate_pick_filter(
                    answers,
                    &effects::Filter::controlled_by(rules::Players::Opponents),
                    context
                ),
                Err(legality::TranslationError::Untranslatable(
                    rules::controlled_by(rules::Players::Opponents)
                ))
            );
        })
        .unwrap();
    }

    #[test]
    fn any_splits_into_one_body_per_branch() {
        let (mut game, _) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            let bodies = translate_pick_filter(answers, &effects::any_target(), context).unwrap();
            assert_eq!(bodies.len(), 2, "creatures and players match separately");
            assert!(
                bodies.iter().any(|body| body.iter().any(|literal| matches!(
                    literal,
                    Literal::Pos(atom) if *atom.rel == *legality::DatalogLegality::PLAYER_FACT
                ))),
                "the player branch reads the player fact"
            );
        })
        .unwrap();
    }

    #[test]
    fn an_unresolvable_is_never_matches_while_its_negation_always_does() {
        let (mut game, _) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_filter(answers, &effects::Filter::source(), context),
                Ok(Vec::new()),
                "nothing is the missing source entity"
            );
            assert_eq!(
                translate_pick_filter(answers, &!effects::Filter::source(), context),
                Ok(vec![Vec::new()]),
                "everything is not the missing source entity"
            );
        })
        .unwrap();
    }
}
