use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::datalog;

pub fn translate_controller_of_holder(subject: &'static str) -> Vec<Literal> {
    vec![Literal::Pos(Atom {
        rel: datalog::Solver::CONTROLLER,
        terms: vec![Term::Var(datalog::Solver::PLAYER_VAR), Term::Var(subject)],
    })]
}

#[cfg(test)]
mod tests {
    use crate::datalog;

    use super::translate_controller_of_holder;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        assert_eq!(
            translate_controller_of_holder(datalog::Solver::CARD_VAR),
            vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONTROLLER,
                terms: vec![
                    Term::Var(datalog::Solver::PLAYER_VAR),
                    Term::Var(datalog::Solver::CARD_VAR),
                ],
            })]
        );
    }
}
