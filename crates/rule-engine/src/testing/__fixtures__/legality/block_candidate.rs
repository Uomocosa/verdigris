use frogmyr::Atom;
use frogmyr::Term;

use crate::datalog;

#[must_use]
pub fn block_candidate() -> Atom {
    Atom {
        rel: datalog::Solver::BLOCK_CANDIDATE,
        terms: vec![
            Term::Var(datalog::Solver::CARD_VAR),
            Term::Var(datalog::Solver::PLAYER_VAR),
        ],
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Term;

    use super::block_candidate;
    use crate::datalog;

    #[test]
    fn test_usage() {
        assert_eq!(
            block_candidate(),
            Atom {
                rel: datalog::Solver::BLOCK_CANDIDATE,
                terms: vec![
                    Term::Var(datalog::Solver::CARD_VAR),
                    Term::Var(datalog::Solver::PLAYER_VAR),
                ],
            }
        );
    }
}
