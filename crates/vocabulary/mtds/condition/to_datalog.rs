use crate::logic;

use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;

pub fn to_datalog(
    condition: &logic::Condition,
    scope: &mut Scope,
) -> Result<Vec<Literal>, EngineError> {
    let subject = Term::Var("X");
    condition.to_datalog_as(scope, subject)
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::to_datalog;

    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::EngineError;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        let condition = terms::ArgId("amount").is_amount(card_text::exactly(0));
        let mut scope = Scope::new("120.8/zero-damage");
        let amount_fact = Literal::Pos(Atom {
            rel: Rel("event_arg"),
            terms: vec![Term::Val(Value::Sym("amount")), Term::Var("V0")],
        });
        assert_eq!(
            to_datalog(&condition, &mut scope),
            Ok(vec![
                amount_fact,
                Literal::Cmp(Term::Var("V0"), CmpOp::Eq, Term::Val(Value::Int(0))),
            ])
        );
    }

    #[test]
    fn negated_amount_flips_the_comparison() {
        let condition = !(!terms::ArgId("amount").is_amount(card_text::exactly(0)));
        let mut scope = Scope::new("120.8/zero-damage");
        let amount_fact = Literal::Pos(Atom {
            rel: Rel("event_arg"),
            terms: vec![Term::Val(Value::Sym("amount")), Term::Var("V0")],
        });
        assert_eq!(
            to_datalog(&condition, &mut scope),
            Ok(vec![
                amount_fact,
                Literal::Cmp(Term::Var("V0"), CmpOp::Eq, Term::Val(Value::Int(0))),
            ])
        );
        let negated = !terms::ArgId("amount").is_amount(card_text::exactly(0));
        let amount_fact = Literal::Pos(Atom {
            rel: Rel("event_arg"),
            terms: vec![Term::Val(Value::Sym("amount")), Term::Var("V0")],
        });
        assert_eq!(
            to_datalog(&negated, &mut scope),
            Ok(vec![
                amount_fact,
                Literal::Cmp(Term::Var("V0"), CmpOp::Ne, Term::Val(Value::Int(0))),
            ])
        );
    }

    #[test]
    fn unsupported_conditions_are_explicitly_untranslatable() {
        let mut scope = Scope::new("test/untranslatable");
        assert_eq!(
            to_datalog(&logic::Condition::Enchanted, &mut scope),
            Err(EngineError::Untranslatable {
                what: "Condition::Enchanted",
            })
        );
    }
}
