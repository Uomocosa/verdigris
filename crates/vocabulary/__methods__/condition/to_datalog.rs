use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;
use frogmyr::traits::to_datalog::ToDatalog;

use crate::rules;

pub fn to_datalog(
    condition: &rules::Condition,
    scope: &mut Scope,
) -> Result<Vec<Literal>, EngineError> {
    let unsupported = |what| Err::<Vec<Literal>, EngineError>(EngineError::Untranslatable { what });
    match condition {
        rules::Condition::Has(_) => unsupported("Condition::Has"),
        rules::Condition::HasKeyword(_) => unsupported("Condition::HasKeyword"),
        rules::Condition::PointsTo(_, _) => unsupported("Condition::PointsTo"),
        rules::Condition::Is(_) => unsupported("Condition::Is"),
        rules::Condition::CardType(_) => unsupported("Condition::CardType"),
        rules::Condition::Color(_) => unsupported("Condition::Color"),
        rules::Condition::Subtype(_) => unsupported("Condition::Subtype"),
        rules::Condition::Supertype(_) => unsupported("Condition::Supertype"),
        rules::Condition::Spell => unsupported("Condition::Spell"),
        rules::Condition::ControlledBy(_) => unsupported("Condition::ControlledBy"),
        rules::Condition::OwnedBy(_) => unsupported("Condition::OwnedBy"),
        rules::Condition::Enchanted => unsupported("Condition::Enchanted"),
        rules::Condition::Characteristic(_, _) => unsupported("Condition::Characteristic"),
        rules::Condition::PlayerValue(_, _) => unsupported("Condition::PlayerValue"),
        rules::Condition::Of(_, _) => unsupported("Condition::Of"),
        rules::Condition::Each(_, _) => unsupported("Condition::Each"),
        rules::Condition::AnyPlayer(_, _) => unsupported("Condition::AnyPlayer"),
        rules::Condition::All(_) => unsupported("Condition::All"),
        rules::Condition::Any(_) => unsupported("Condition::Any"),
        rules::Condition::Not(inner) => match inner.as_ref() {
            rules::Condition::Not(nested) => nested.to_datalog(scope),
            rules::Condition::ArgAmount(arg, comparison) => Ok(vec![Literal::Cmp(
                scope.arg(**arg),
                comparison.negated_cmp_op(),
                Term::Val(Value::Int(comparison.threshold())),
            )]),
            _other => unsupported("Condition::Not"),
        },
        rules::Condition::True => Ok(Vec::new()),
        rules::Condition::InZone(_, _) => unsupported("Condition::InZone"),
        rules::Condition::StepIs(_) => unsupported("Condition::StepIs"),
        rules::Condition::StackEmpty => unsupported("Condition::StackEmpty"),
        rules::Condition::ActivePlayer(_) => unsupported("Condition::ActivePlayer"),
        rules::Condition::HasPriority(_) => unsupported("Condition::HasPriority"),
        rules::Condition::ArgAmount(arg, comparison) => Ok(vec![Literal::Cmp(
            scope.arg(**arg),
            comparison.to_datalog(scope)?,
            Term::Val(Value::Int(comparison.threshold())),
        )]),
        rules::Condition::ArgAtLeastRemainingToughness(_) => {
            unsupported("Condition::ArgAtLeastRemainingToughness")
        }
        rules::Condition::Count(_, _) => unsupported("Condition::Count"),
        rules::Condition::CausedBy(_) => unsupported("Condition::CausedBy"),
        rules::Condition::Happened(_, _) => unsupported("Condition::Happened"),
        rules::Condition::LandPlayAvailable(_) => unsupported("Condition::LandPlayAvailable"),
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::CmpOp;
    use frogmyr::EngineError;
    use frogmyr::Literal;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::rules;

    use super::to_datalog;

    #[test]
    fn test_usage() {
        let condition = rules::ArgId("amount").is(rules::exactly(0));
        let mut scope = Scope::new("120.8/zero-damage");
        assert_eq!(
            to_datalog(&condition, &mut scope),
            Ok(vec![Literal::Cmp(
                Term::Var("V0"),
                CmpOp::Eq,
                Term::Val(Value::Int(0)),
            )])
        );
    }

    #[test]
    fn negated_amount_flips_the_comparison() {
        let condition = !(!rules::ArgId("amount").is(rules::exactly(0)));
        let mut scope = Scope::new("120.8/zero-damage");
        assert_eq!(
            to_datalog(&condition, &mut scope),
            Ok(vec![Literal::Cmp(
                Term::Var("V0"),
                CmpOp::Eq,
                Term::Val(Value::Int(0)),
            )])
        );
        let negated = !rules::ArgId("amount").is(rules::exactly(0));
        assert_eq!(
            to_datalog(&negated, &mut scope),
            Ok(vec![Literal::Cmp(
                Term::Var("V0"),
                CmpOp::Ne,
                Term::Val(Value::Int(0)),
            )])
        );
    }

    #[test]
    fn unsupported_conditions_are_explicitly_untranslatable() {
        let mut scope = Scope::new("test/untranslatable");
        assert_eq!(
            to_datalog(&rules::Condition::StackEmpty, &mut scope),
            Err(EngineError::Untranslatable {
                what: "Condition::StackEmpty",
            })
        );
    }
}
