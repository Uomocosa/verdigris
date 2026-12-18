use frogmyr::Atom;
use frogmyr::Rel;
use frogmyr::Term;

use crate::datalog;

pub fn triple(name: &'static str) -> Atom {
    Atom {
        rel: Rel(name),
        terms: vec![
            Term::Var("CH"),
            Term::Var(datalog::Solver::X_VAR),
            Term::Var("S"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Rel;
    use frogmyr::Term;

    use crate::datalog;

    use super::triple;

    #[test]
    fn test_usage() {
        assert_eq!(
            triple("pick_match"),
            Atom {
                rel: Rel("pick_match"),
                terms: vec![
                    Term::Var("CH"),
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var("S"),
                ],
            }
        );
    }
}
