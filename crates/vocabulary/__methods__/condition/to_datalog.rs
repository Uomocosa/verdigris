use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Scope;

use crate::rules;

pub fn to_datalog(
    condition: &rules::Condition,
    scope: &mut Scope,
) -> Result<Vec<Literal>, EngineError> {
    let subject = scope.subject();
    condition.to_datalog_as(scope, subject)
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
        let condition = rules::ArgId("amount").is_amount(rules::exactly(0));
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
        let condition = !(!rules::ArgId("amount").is_amount(rules::exactly(0)));
        let mut scope = Scope::new("120.8/zero-damage");
        assert_eq!(
            to_datalog(&condition, &mut scope),
            Ok(vec![Literal::Cmp(
                Term::Var("V0"),
                CmpOp::Eq,
                Term::Val(Value::Int(0)),
            )])
        );
        let negated = !rules::ArgId("amount").is_amount(rules::exactly(0));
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
            to_datalog(
                &rules::Condition::Color(crate::cards::Color::Black),
                &mut scope
            ),
            Err(EngineError::Untranslatable {
                what: "Condition::Color",
            })
        );
    }
}
