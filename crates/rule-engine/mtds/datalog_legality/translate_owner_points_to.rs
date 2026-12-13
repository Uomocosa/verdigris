use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::legality;

pub fn translate_owner_points_to(subject: &'static str) -> Vec<Literal> {
    vec![Literal::Pos(Atom {
        rel: legality::DatalogLegality::OWNER,
        terms: vec![
            Term::Var(subject),
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
        ],
    })]
}

#[cfg(test)]
mod tests {
    use crate::legality;

    use super::translate_owner_points_to;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        assert_eq!(
            translate_owner_points_to(legality::DatalogLegality::CARD_VAR),
            vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::OWNER,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            })]
        );
    }
}
