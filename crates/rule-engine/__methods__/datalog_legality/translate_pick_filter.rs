use crate::effects;
use crate::legality;
use crate::rules;
use frogmyr::Literal;

pub fn translate_pick_filter(
    filter: &effects::Filter,
) -> Result<Vec<Literal>, legality::TranslationError> {
    fn recursion(condition: &rules::Condition) -> Result<Vec<Literal>, legality::TranslationError> {
        match condition {
            rules::Condition::All(children) => {
                let mut literals = Vec::new();
                for child in children {
                    literals.extend(recursion(child)?);
                }
                Ok(literals)
            }
            rules::Condition::True => Ok(Vec::new()),
            _ => legality::DatalogLegality::translate_subject_condition(condition, "C")?
                .map_or_else(
                    || {
                        Err(legality::TranslationError::Untranslatable(
                            condition.clone(),
                        ))
                    },
                    Ok,
                ),
        }
    }
    recursion(filter)
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::effects;
    use crate::legality;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::translate_pick_filter;

    #[test]
    fn test_usage() {
        assert_eq!(
            translate_pick_filter(&effects::creature()),
            Ok(vec![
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
            ])
        );
        assert_eq!(
            translate_pick_filter(&effects::Filter::controlled_by(rules::Players::Opponents)),
            Err(legality::TranslationError::Untranslatable(
                rules::controlled_by(rules::Players::Opponents)
            ))
        );
    }
}
