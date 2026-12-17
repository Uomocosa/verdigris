use frogmyr::Atom;
use frogmyr::Term;

use crate::datalog;

#[must_use]
pub fn play_candidate() -> Atom {
    Atom {
        rel: datalog::Solver::PLAY_CANDIDATE,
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

    use super::play_candidate;
    use crate::datalog;

    #[test]
    fn test_usage() {
        assert_eq!(
            play_candidate(),
            Atom {
                rel: datalog::Solver::PLAY_CANDIDATE,
                terms: vec![
                    Term::Var(datalog::Solver::CARD_VAR),
                    Term::Var(datalog::Solver::PLAYER_VAR),
                ],
            }
        );
    }
}
