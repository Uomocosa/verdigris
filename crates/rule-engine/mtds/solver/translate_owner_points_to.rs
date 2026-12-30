use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::datalog;

pub fn translate_owner_points_to(subject: &'static str) -> Vec<Literal> {
    vec![Literal::Pos(Atom {
        rel: datalog::OWNER,
        terms: vec![Term::Var(subject), Term::Var(datalog::Y_VAR)],
    })]
}

#[cfg(test)]
mod tests {
    use crate::datalog;

    use super::translate_owner_points_to;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        assert_eq!(
            translate_owner_points_to(datalog::X_VAR),
            vec![Literal::Pos(Atom {
                rel: datalog::OWNER,
                terms: vec![Term::Var(datalog::X_VAR), Term::Var(datalog::Y_VAR),],
            })]
        );
    }
}
