use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;

use crate::rules;

pub fn to_datalog_holds(
    condition: &rules::Condition,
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
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::cards;
    use crate::rules;

    use super::to_datalog_holds;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("test/holds");
        let subject = scope.subject();
        let atom = to_datalog_holds(&rules::has::<cards::Tapped>(), &mut scope, subject).unwrap();
        assert_eq!(
            atom,
            Atom {
                rel: Rel("holds_0"),
                terms: vec![Term::Var("C"), Term::Var("P")],
            }
        );
        assert_eq!(
            scope.take_rules(),
            vec![Rule {
                head: atom,
                body: vec![Literal::Pos(Atom {
                    rel: Rel("has"),
                    terms: vec![Term::Var("C"), Term::Val(Value::Sym("tapped"))],
                })],
            }]
        );
    }
}
