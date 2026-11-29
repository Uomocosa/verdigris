use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::effects;
use crate::legality;

pub fn build_pick_program(
    filter: &effects::Filter,
) -> Result<frogmyr::Program, legality::TranslationError> {
    let mut match_body = vec![Literal::Pos(Atom {
        rel: Rel("pick_candidate"),
        terms: vec![Term::Var("CH"), Term::Var("C"), Term::Var("S")],
    })];
    match_body.extend(legality::DatalogLegality::translate_pick_filter(filter)?);
    Ok(frogmyr::Program {
        rules: vec![
            Rule {
                head: Atom {
                    rel: Rel("pick_match"),
                    terms: vec![Term::Var("CH"), Term::Var("C"), Term::Var("S")],
                },
                body: match_body,
            },
            Rule {
                head: Atom {
                    rel: legality::DatalogLegality::VIOLATES,
                    terms: vec![
                        Term::Var("CH"),
                        Term::Var("C"),
                        Term::Var("S"),
                        Term::Val(Value::Sym("pick/not-matching")),
                    ],
                },
                body: vec![
                    Literal::Pos(Atom {
                        rel: Rel("pick_candidate"),
                        terms: vec![Term::Var("CH"), Term::Var("C"), Term::Var("S")],
                    }),
                    Literal::Neg(Atom {
                        rel: Rel("pick_match"),
                        terms: vec![Term::Var("CH"), Term::Var("C"), Term::Var("S")],
                    }),
                ],
            },
        ],
    }
    .canonical())
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::legality;

    use super::build_pick_program;

    #[test]
    fn test_usage() {
        let program = build_pick_program(&effects::creature()).unwrap();
        assert_eq!(program.rules.len(), 2);
        assert!(program.rules.iter().any(|rule| *rule.head.rel == "pick_match"));
        assert!(
            program.rules.iter().any(|rule| *rule.head.rel == *legality::DatalogLegality::VIOLATES)
        );
        assert!(
            build_pick_program(&effects::Filter::controlled_by(
                crate::rules::Players::Opponents
            ))
            .is_err()
        );
    }
}
