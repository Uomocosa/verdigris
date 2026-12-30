use crate::logic;

use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;

pub fn to_datalog_holds(
    condition: &logic::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Result<Atom, EngineError> {
    let head = Atom {
        rel: scope.fresh_holds(),
        terms: vec![scope.subject(), scope.player()],
    };
    let body = condition.to_datalog_as(scope, subject)?;
    scope.push_rule(Rule {
        head: head.clone(),
        body,
    });
    Ok(head)
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::datalog;
    use crate::terms;

    use super::to_datalog_holds;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("test/holds");
        let subject = scope.subject();
        let atom =
            to_datalog_holds(&card_text::has::<terms::Tapped>(), &mut scope, subject).unwrap();
        assert_eq!(
            atom,
            Atom {
                rel: Rel("holds_0"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Var(datalog::constants::Y_VAR)
                ],
            }
        );
        assert_eq!(
            scope.take_rules(),
            vec![Rule {
                head: atom,
                body: vec![Literal::Pos(Atom {
                    rel: Rel("has"),
                    terms: vec![
                        Term::Var(datalog::constants::X_VAR),
                        Term::Val(Value::Sym("tapped"))
                    ],
                })],
            }]
        );
    }
}
