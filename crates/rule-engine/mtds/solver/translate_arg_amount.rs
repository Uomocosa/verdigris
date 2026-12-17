use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::datalog::constants::EVENT_ARG;

use crate::datalog;

pub fn translate_arg_amount(
    condition: &rules::Condition,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let rules::Condition::ArgAmount(arg, comparison) = condition else {
        return Err(datalog::TranslationError::Untranslatable(condition.clone()));
    };
    let Some(threshold) = comparison.fixed() else {
        return Err(datalog::TranslationError::Untranslatable(condition.clone()));
    };
    let operator = match comparison {
        rules::Comparison::OrMore(_) => frogmyr::CmpOp::Ge,
        rules::Comparison::OrLess(_) => frogmyr::CmpOp::Le,
        rules::Comparison::Exactly(_) => frogmyr::CmpOp::Eq,
        rules::Comparison::GreaterThan(_) => frogmyr::CmpOp::Gt,
        rules::Comparison::LessThan(_) => frogmyr::CmpOp::Lt,
        rules::Comparison::Characteristic(..) | rules::Comparison::PlayerQuantity(..) => {
            return Err(datalog::TranslationError::Untranslatable(condition.clone()));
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
    use crate::testing::EventKind;
    use crate::testing::SnapshotC;
    use crate::testing::TestResult;
    use crate::testing::datalog_derived;
    use crate::testing::sample;
    use crate::testing::snapshot_c;
    use frogmyr::Value;

    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;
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
            Err(crate::datalog::TranslationError::Untranslatable(
                rules::Condition::True
            ))
        );
    }

    #[test]
    #[rustfmt::skip]
    fn arg_amount_on_activate() -> TestResult {
        let SnapshotC { mut game, hateflayer, p1, .. } = snapshot_c()?;
        let condition = events::Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0));
        let sampled = sample(&condition);
        assert_eq!(sampled.event, EventKind::Activate);
        game.read_rules(|answers, _legal| {
            let event = events::Activate { permanent: hateflayer, player: p1.id, permanent_symbols: 1, ability: 0 };
            let rust = answers.rules.eval(&condition, &event, Some(hateflayer));
            let (derived, root) = match datalog_derived::<events::Activate>(answers, &event, p1.id, &condition) {
                Ok(found) => found,
                Err(error) => panic!("ArgAmount: datalog translation failed: {error:?}"),
            };
            let in_datalog = derived.contains(&root.rel, &[Value::Entity(hateflayer.to_bits()), Value::Entity(p1.id.to_bits())]);
            assert_eq!(rust, in_datalog, "ArgAmount: Rust and Datalog disagree for hateflayer holder {:?}", p1.id);
            assert!(rust, "ArgAmount: unexpected value for hateflayer holder {:?}", p1.id);
        }).unwrap();
        Ok(())
    }
}
