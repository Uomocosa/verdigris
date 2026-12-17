use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;
use crate::turns;

pub fn step_literal(step: turns::Step) -> Vec<Literal> {
    vec![Literal::Pos(Atom {
        rel: datalog::Solver::STEP,
        terms: vec![Term::Val(Value::Sym(datalog::Solver::step_symbol(step)))],
    })]
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::turns;

    use super::step_literal;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        assert_eq!(
            step_literal(turns::Step::Upkeep),
            vec![Literal::Pos(Atom {
                rel: datalog::Solver::STEP,
                terms: vec![Term::Val(Value::Sym("Upkeep"))],
            })]
        );
    }
}
