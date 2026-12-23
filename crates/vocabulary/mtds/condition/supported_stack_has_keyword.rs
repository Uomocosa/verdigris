use crate::datalog;
use crate::logic;

use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

pub fn supported_stack_has_keyword(condition: &logic::Condition) -> Vec<Literal> {
    let logic::Condition::StackHasKeyword(keyword) = condition else {
        return Vec::new();
    };
    let object = Term::Var(datalog::constants::STACK_OBJECT_VAR);
    vec![
        Literal::Pos(Atom {
            rel: datalog::constants::ON_STACK,
            terms: vec![object],
        }),
        Literal::Pos(Atom {
            rel: datalog::constants::HAS_KEYWORD,
            terms: vec![object, Term::Val(Value::Sym(keyword.0))],
        }),
    ]
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::logic;
    use crate::terms;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::supported_stack_has_keyword;

    #[test]
    fn test_usage() {
        let literals = supported_stack_has_keyword(&logic::Condition::StackHasKeyword(
            terms::KeywordId("702.61/split-second"),
        ));
        let object = Term::Var(datalog::constants::STACK_OBJECT_VAR);
        assert_eq!(
            literals,
            vec![
                Literal::Pos(Atom {
                    rel: datalog::constants::ON_STACK,
                    terms: vec![object],
                }),
                Literal::Pos(Atom {
                    rel: datalog::constants::HAS_KEYWORD,
                    terms: vec![object, Term::Val(Value::Sym("702.61/split-second"))],
                }),
            ],
            "an on_stack object and its keyword share one existential variable"
        );
    }
}
