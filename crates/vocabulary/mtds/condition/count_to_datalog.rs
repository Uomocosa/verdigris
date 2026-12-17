use crate::datalog;
use crate::logic;

use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;

pub fn count_to_datalog(
    condition: &logic::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Result<Vec<Literal>, EngineError> {
    let logic::Condition::CountOf(filter, comparison) = condition else {
        return condition.unsupported();
    };
    let positive = |relation: Rel, terms: Vec<Term>| {
        Literal::Pos(Atom {
            rel: relation,
            terms,
        })
    };
    match comparison {
        logic::Comparison::OrMore(1) | logic::Comparison::GreaterThan(0) => {
            let object = scope.fresh_var();
            filter.to_datalog_as(scope, object)
        }
        logic::Comparison::OrMore(threshold) if *threshold >= 2 => {
            let object = scope.fresh_var();
            let mut body = Vec::new();
            for literal in filter.to_datalog_as(scope, object)? {
                match literal {
                    Literal::Pos(atom) => body.push(atom),
                    _ => return condition.unsupported(),
                }
            }
            Ok(vec![
                positive(datalog::constants::CANDIDATE, vec![subject, Term::Var("Y")]),
                Literal::Count { output: "N", body },
                Literal::Cmp(
                    Term::Var("N"),
                    CmpOp::Ge,
                    Term::Val(Value::Int(i64::from(*threshold))),
                ),
            ])
        }
        _ => condition.unsupported(),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::traits::to_datalog::ToDatalog;

    use super::count_to_datalog;

    #[test]
    fn test_usage() {
        let count = card_text::count(card_text::creature()).is(card_text::at_least(2));
        let mut scope = Scope::new("test/count");
        let subject = Term::Var("X");
        let literals = count_to_datalog(&count, &mut scope, subject).unwrap();
        assert_eq!(literals.len(), 3);
        let mut scope = Scope::new("test/count");
        assert_eq!(count.to_datalog(&mut scope).unwrap().len(), 3);
    }
}
