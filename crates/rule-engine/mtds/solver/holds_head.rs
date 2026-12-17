use frogmyr::Atom;
use frogmyr::Term;

use crate::datalog;

pub fn holds_head(index: usize) -> Atom {
    Atom {
        rel: datalog::Solver::holds_name(index),
        terms: vec![
            Term::Var(datalog::Solver::CARD_VAR),
            Term::Var(datalog::Solver::PLAYER_VAR),
        ],
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use frogmyr::Atom;
    use frogmyr::Rel;
    use frogmyr::Term;

    use super::holds_head;

    #[test]
    fn test_usage() {
        assert_eq!(
            holds_head(2),
            Atom {
                rel: Rel("holds_2"),
                terms: vec![
                    Term::Var(datalog::Solver::CARD_VAR),
                    Term::Var(datalog::Solver::PLAYER_VAR),
                ],
            }
        );
    }

    #[test]
    fn holds_names_are_unbounded() {
        let past = holds_head(64);
        let far = holds_head(500);
        assert_eq!(*past.rel, "holds_64");
        assert_eq!(*far.rel, "holds_500");
        assert_ne!(past.rel, far.rel);
        assert_eq!(datalog::Solver::holds_index(past.rel), Some(64));
        assert_eq!(datalog::Solver::holds_index(far.rel), Some(500));
        assert_eq!(datalog::Solver::holds_index(Rel("candidate")), None);
    }
}
