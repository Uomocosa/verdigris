use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::datalog;
use crate::rules;

pub fn translate_active_player_of_owner(
    condition: &rules::Condition,
    subject: &'static str,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let rules::Condition::ActivePlayer(rules::ArgRef::OwnerOf(_)) = condition else {
        return Err(datalog::TranslationError::Untranslatable(condition.clone()));
    };
    Ok(vec![
        Literal::Pos(Atom {
            rel: datalog::Solver::OWNER,
            terms: vec![
                Term::Var(subject),
                Term::Var(datalog::Solver::CONTROLLER_VAR),
            ],
        }),
        Literal::Pos(Atom {
            rel: datalog::Solver::ACTIVE,
            terms: vec![Term::Var(datalog::Solver::CONTROLLER_VAR)],
        }),
    ])
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::rules;

    use super::translate_active_player_of_owner;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        let condition =
            rules::Condition::ActivePlayer(rules::ArgRef::OwnerOf(events::Activate::PERMANENT));
        assert_eq!(
            translate_active_player_of_owner(&condition, datalog::Solver::CARD_VAR),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::OWNER,
                    terms: vec![
                        Term::Var(datalog::Solver::CARD_VAR),
                        Term::Var(datalog::Solver::CONTROLLER_VAR),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ACTIVE,
                    terms: vec![Term::Var(datalog::Solver::CONTROLLER_VAR)],
                }),
            ])
        );
    }
}
