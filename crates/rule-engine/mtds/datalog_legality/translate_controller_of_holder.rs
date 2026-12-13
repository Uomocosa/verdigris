use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::legality;

pub fn translate_controller_of_holder(subject: &'static str) -> Vec<Literal> {
    vec![Literal::Pos(Atom {
        rel: legality::DatalogLegality::CONTROLLER,
        terms: vec![
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
            Term::Var(subject),
        ],
    })]
}

#[cfg(test)]
mod tests {
    use crate::legality;

    use super::translate_controller_of_holder;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        assert_eq!(
            translate_controller_of_holder(legality::DatalogLegality::CARD_VAR),
            vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                ],
            })]
        );
    }
}
