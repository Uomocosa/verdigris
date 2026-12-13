use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::datalog::constants::EVENT_ARG;

use crate::legality;

pub fn translate_arg_amount(
    condition: &rules::Condition,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let rules::Condition::ArgAmount(arg, comparison) = condition else {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    };
    let Some(threshold) = comparison.fixed() else {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    };
    let operator = match comparison {
        rules::Comparison::OrMore(_) => frogmyr::CmpOp::Ge,
        rules::Comparison::OrLess(_) => frogmyr::CmpOp::Le,
        rules::Comparison::Exactly(_) => frogmyr::CmpOp::Eq,
        rules::Comparison::GreaterThan(_) => frogmyr::CmpOp::Gt,
        rules::Comparison::LessThan(_) => frogmyr::CmpOp::Lt,
        rules::Comparison::Characteristic(..) | rules::Comparison::PlayerQuantity(..) => {
            return Err(legality::TranslationError::Untranslatable(
                condition.clone(),
            ));
        }
    };
    let amount = Term::Var("A");
    Ok(vec![
        Literal::Pos(Atom {
            rel: EVENT_ARG,
            terms: vec![Term::Val(Value::Sym(**arg)), amount],
        }),
        Literal::Cmp(
            amount,
            operator,
            Term::Val(Value::Int(i64::from(threshold))),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::datalog::constants::EVENT_ARG;

    use super::translate_arg_amount;

    #[test]
    fn test_usage() {
        let amount = events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0));
        assert_eq!(
            translate_arg_amount(&amount),
            Ok(vec![
                Literal::Pos(frogmyr::Atom {
                    rel: EVENT_ARG,
                    terms: vec![
                        Term::Val(Value::Sym(*events::Activate::PERMANENT_SYMBOLS)),
                        Term::Var("A"),
                    ],
                }),
                Literal::Cmp(Term::Var("A"), CmpOp::Gt, Term::Val(Value::Int(0))),
            ])
        );
        assert_eq!(
            translate_arg_amount(&rules::Condition::True),
            Err(crate::legality::TranslationError::Untranslatable(
                rules::Condition::True
            ))
        );
    }
}
