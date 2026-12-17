use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

use crate::datalog;

pub fn source_of_holds(
    child: Atom,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Atom {
    let head = datalog::Solver::holds_head(*next_hold);
    *next_hold = next_hold.saturating_add(1);
    holds.push(Rule {
        head: head.clone(),
        body: vec![
            Literal::Pos(candidate.clone()),
            Literal::Pos(Atom {
                rel: datalog::Solver::SOURCE_OF,
                terms: vec![
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var(datalog::Solver::SOURCE_VAR),
                ],
            }),
            Literal::Pos(child),
        ],
    });
    head
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Rel;
    use frogmyr::Term;

    use crate::datalog;

    use super::source_of_holds;

    #[test]
    fn test_usage() {
        let candidate = Atom {
            rel: Rel("candidate"),
            terms: vec![
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
            ],
        };
        let child = Atom {
            rel: Rel("holds_0"),
            terms: vec![Term::Var("SOURCE"), Term::Var(datalog::Solver::Y_VAR)],
        };
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let head = source_of_holds(child.clone(), &candidate, &mut holds, &mut next_hold);
        assert_eq!(head, datalog::Solver::holds_head(0));
        assert_eq!(next_hold, 1);
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head,
                body: vec![
                    frogmyr::Literal::Pos(candidate),
                    frogmyr::Literal::Pos(Atom {
                        rel: datalog::Solver::SOURCE_OF,
                        terms: vec![Term::Var(datalog::Solver::Y_VAR), Term::Var("SOURCE")],
                    }),
                    frogmyr::Literal::Pos(child),
                ],
            }]
        );
    }
}
