use crate::datalog;
use crate::rules;
use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;

pub fn translate_subject_is_one_of_these_players(
    set: rules::Players,
    subject: &'static str,
) -> Option<Vec<Literal>> {
    let term = Term::Var(subject);
    let player_fact = Literal::Pos(Atom {
        rel: datalog::Solver::PLAYER_FACT,
        terms: vec![term],
    });
    let you = Term::Var(datalog::Solver::Y_VAR);
    match set {
        rules::Players::All => Some(vec![player_fact]),
        rules::Players::You => Some(vec![player_fact, Literal::Cmp(term, CmpOp::Eq, you)]),
        rules::Players::Opponents => Some(vec![
            player_fact,
            Literal::Pos(Atom {
                rel: datalog::Solver::OPPONENT,
                terms: vec![you, term],
            }),
        ]),
        rules::Players::OtherThan(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::rules;
    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;

    use super::translate_subject_is_one_of_these_players;

    #[test]
    fn test_usage() {
        let player_fact = |subject: &'static str| {
            Literal::Pos(Atom {
                rel: datalog::Solver::PLAYER_FACT,
                terms: vec![Term::Var(subject)],
            })
        };
        assert_eq!(
            translate_subject_is_one_of_these_players(rules::Players::All, datalog::Solver::X_VAR),
            Some(vec![player_fact(datalog::Solver::X_VAR)])
        );
        assert_eq!(
            translate_subject_is_one_of_these_players(rules::Players::You, datalog::Solver::X_VAR),
            Some(vec![
                player_fact(datalog::Solver::X_VAR),
                Literal::Cmp(
                    Term::Var(datalog::Solver::X_VAR),
                    CmpOp::Eq,
                    Term::Var(datalog::Solver::Y_VAR)
                ),
            ])
        );
        assert_eq!(
            translate_subject_is_one_of_these_players(
                rules::Players::Opponents,
                datalog::Solver::X_VAR
            ),
            Some(vec![
                player_fact(datalog::Solver::X_VAR),
                Literal::Pos(Atom {
                    rel: datalog::Solver::OPPONENT,
                    terms: vec![
                        Term::Var(datalog::Solver::Y_VAR),
                        Term::Var(datalog::Solver::X_VAR)
                    ],
                }),
            ])
        );
        assert_eq!(
            translate_subject_is_one_of_these_players(
                rules::Players::OtherThan(rules::ArgRef::Entity(
                    bevy::prelude::Entity::PLACEHOLDER
                )),
                datalog::Solver::X_VAR
            ),
            None,
            "other than a named player needs that player grounded, which a subject condition cannot do"
        );
    }
}
