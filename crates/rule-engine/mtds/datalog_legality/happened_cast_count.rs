use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::legality;
use crate::rules;

pub fn happened_cast_count(
    condition: &rules::Condition,
    comparison: &rules::Comparison,
    candidate_is_cast: bool,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let (operator, threshold) = match comparison {
        rules::Comparison::OrMore(threshold) => (frogmyr::CmpOp::Ge, *threshold),
        rules::Comparison::OrLess(threshold) => (frogmyr::CmpOp::Le, *threshold),
        rules::Comparison::Exactly(threshold) => (frogmyr::CmpOp::Eq, *threshold),
        rules::Comparison::GreaterThan(threshold) => (frogmyr::CmpOp::Gt, *threshold),
        rules::Comparison::LessThan(threshold) => (frogmyr::CmpOp::Lt, *threshold),
        rules::Comparison::Characteristic(..) | rules::Comparison::PlayerQuantity(..) => {
            return Err(legality::TranslationError::Untranslatable(
                condition.clone(),
            ));
        }
    };
    let threshold = if candidate_is_cast {
        threshold.saturating_sub(1)
    } else {
        threshold
    };
    Ok(vec![
        Literal::Count {
            output: "N",
            body: vec![Atom {
                rel: legality::DatalogLegality::DID_CAST,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    Term::Var("DC"),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            }],
        },
        Literal::Cmp(
            Term::Var("N"),
            operator,
            Term::Val(Value::Int(i64::from(threshold))),
        ),
    ])
}

// no test_usage necessary
