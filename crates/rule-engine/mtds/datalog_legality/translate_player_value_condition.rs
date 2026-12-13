use crate::legality;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

pub fn translate_player_value_condition(
    condition: &rules::Condition,
    quantity: rules::PlayerQuantity,
    comparison: &rules::Comparison,
    subject: &'static str,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let rules::PlayerQuantity::Counters(kind) = quantity else {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    };
    let Some((operator, threshold)) = legality::DatalogLegality::comparison_operator(comparison)
    else {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    };
    Ok(vec![
        Literal::Pos(Atom {
            rel: legality::DatalogLegality::COUNTERS,
            terms: vec![
                Term::Var(subject),
                Term::Val(Value::Sym(*kind)),
                Term::Var("N"),
            ],
        }),
        Literal::Cmp(
            Term::Var("N"),
            operator,
            Term::Val(Value::Int(i64::from(threshold))),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use crate::counters;
    use crate::legality;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::translate_player_value_condition;

    #[test]
    fn test_usage() {
        let counters = rules::counters(counters::POISON).is(rules::Value(1).or_more());
        let rules::Condition::PlayerValue(quantity, comparison) = &counters else {
            panic!("counters(..).is(..) builds a PlayerValue condition");
        };
        assert_eq!(
            translate_player_value_condition(
                &counters,
                *quantity,
                comparison,
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::COUNTERS,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Val(Value::Sym(*counters::POISON)),
                        Term::Var("N"),
                    ],
                }),
                Literal::Cmp(Term::Var("N"), CmpOp::Ge, Term::Val(Value::Int(1))),
            ])
        );
        let life = rules::life().is(rules::Value(10).or_more());
        let rules::Condition::PlayerValue(quantity, comparison) = &life else {
            panic!("life().is(..) builds a PlayerValue condition");
        };
        assert!(
            translate_player_value_condition(
                &life,
                *quantity,
                comparison,
                legality::DatalogLegality::CARD_VAR
            )
            .is_err()
        );
    }
}
