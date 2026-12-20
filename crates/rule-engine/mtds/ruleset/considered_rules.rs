use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;

use crate::datalog;

pub fn considered_rules() -> Vec<Rule> {
    let two = |considered: Rel, plain: Rel| Rule {
        head: Atom {
            rel: considered,
            terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("T")],
        },
        body: vec![
            Literal::Pos(Atom {
                rel: plain,
                terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("T")],
            }),
            Literal::Neg(Atom {
                rel: datalog::Solver::CAST_FORM_CARD,
                terms: vec![Term::Var(datalog::Solver::X_VAR)],
            }),
        ],
    };
    vec![
        two(
            datalog::Solver::CONSIDERED_CARD_TYPE,
            datalog::Solver::CARD_TYPE,
        ),
        two(datalog::Solver::CONSIDERED_COLOR, Rel("color")),
        two(datalog::Solver::CONSIDERED_SUBTYPE, Rel("subtype")),
        two(datalog::Solver::CONSIDERED_SUPERTYPE, Rel("supertype")),
        two(
            datalog::Solver::CONSIDERED_HAS_KEYWORD,
            datalog::Solver::HAS_KEYWORD,
        ),
        Rule {
            head: Atom {
                rel: datalog::Solver::CONSIDERED_CHARACTERISTIC,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var("N"),
                    Term::Var("V"),
                ],
            },
            body: vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::CHARACTERISTIC,
                    terms: vec![
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Var("N"),
                        Term::Var("V"),
                    ],
                }),
                Literal::Neg(Atom {
                    rel: datalog::Solver::CAST_FORM_CARD,
                    terms: vec![Term::Var(datalog::Solver::X_VAR)],
                }),
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Literal;

    use super::considered_rules;

    #[test]
    fn test_usage() {
        let rules = considered_rules();
        assert_eq!(rules.len(), 6);
        assert!(rules.iter().all(|rule| {
            rule.body.iter().any(
                |literal| matches!(literal, Literal::Neg(atom) if atom.rel == crate::datalog::Solver::CAST_FORM_CARD),
            )
        }));
    }
}
