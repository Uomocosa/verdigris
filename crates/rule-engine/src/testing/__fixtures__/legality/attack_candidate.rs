use frogmyr::Atom;
use frogmyr::Term;

use crate::legality;

#[must_use]
pub fn attack_candidate() -> Atom {
    Atom {
        rel: legality::DatalogLegality::ATTACK_CANDIDATE,
        terms: vec![
            Term::Var(legality::DatalogLegality::CARD_VAR),
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
        ],
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Term;

    use super::attack_candidate;
    use crate::legality;

    #[test]
    fn test_usage() {
        assert_eq!(
            attack_candidate(),
            Atom {
                rel: legality::DatalogLegality::ATTACK_CANDIDATE,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            }
        );
    }
}
