use crate::legality;
use crate::rules;
use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::terms;

pub fn translate_characteristic_condition(
    condition: &rules::Condition,
    characteristic: rules::Characteristic,
    comparison: &rules::Comparison,
    holder: Option<rules::ArgRef>,
    subject: &'static str,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let name = match characteristic {
        rules::Characteristic::Power => "Power",
        rules::Characteristic::Toughness => "Toughness",
    };
    let term = Term::Var(subject);
    let n = Term::Var("N");
    let subject = Term::Val(Value::Sym(name));
    let untranslatable = || legality::TranslationError::Untranslatable(condition.clone());
    match comparison {
        rules::Comparison::Characteristic(operator, of) => {
            let terms::Subject::One(reference) = of.subject else {
                return Err(untranslatable());
            };
            if holder.is_none_or(|holder| reference != holder) {
                return Err(untranslatable());
            }
            let other_name = match of.characteristic {
                rules::Characteristic::Power => "Power",
                rules::Characteristic::Toughness => "Toughness",
            };
            let other = Term::Var("M");
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CHARACTERISTIC,
                    terms: vec![term, subject, n],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CHARACTERISTIC,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Val(Value::Sym(other_name)),
                        other,
                    ],
                }),
                Literal::Cmp(n, *operator, other),
            ])
        }
        fixed => {
            let (operator, threshold) = match fixed {
                rules::Comparison::OrMore(threshold) => (CmpOp::Ge, *threshold),
                rules::Comparison::OrLess(threshold) => (CmpOp::Le, *threshold),
                rules::Comparison::Exactly(threshold) => (CmpOp::Eq, *threshold),
                rules::Comparison::GreaterThan(threshold) => (CmpOp::Gt, *threshold),
                rules::Comparison::LessThan(threshold) => (CmpOp::Lt, *threshold),
                rules::Comparison::Characteristic(..) | rules::Comparison::PlayerQuantity(..) => {
                    return Err(untranslatable());
                }
            };
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CHARACTERISTIC,
                    terms: vec![term, subject, n],
                }),
                Literal::Cmp(n, operator, Term::Val(Value::Int(i64::from(threshold)))),
            ])
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use crate::rules;

    use super::translate_characteristic_condition;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        let attacker = rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER);
        let stronger = rules::power().is(rules::greater_than(rules::power().of(attacker)));
        let rules::Condition::Characteristic(characteristic, ref comparison) = stronger else {
            panic!("power().is(..) is a characteristic condition");
        };
        assert_eq!(
            translate_characteristic_condition(
                &stronger,
                characteristic,
                comparison,
                Some(attacker),
                legality::DatalogLegality::CARD_VAR
            ),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CHARACTERISTIC,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Val(Value::Sym("Power")),
                        Term::Var("N"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CHARACTERISTIC,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Val(Value::Sym("Power")),
                        Term::Var("M"),
                    ],
                }),
                Literal::Cmp(Term::Var("N"), frogmyr::CmpOp::Gt, Term::Var("M")),
            ])
        );
    }
}
