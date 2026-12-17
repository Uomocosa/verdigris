use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::datalog;
use crate::rules;

pub fn translate_active_player_of_controller(
    condition: &rules::Condition,
    subject: &'static str,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let rules::Condition::ActivePlayer(rules::ArgRef::ControllerOf(_)) = condition else {
        return Err(datalog::TranslationError::Untranslatable(condition.clone()));
    };
    Ok(vec![
        Literal::Pos(Atom {
            rel: datalog::Solver::CONTROLLER,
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

    use super::translate_active_player_of_controller;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        let condition = rules::active_player(events::Attack::ATTACKER.controller());
        assert_eq!(
            translate_active_player_of_controller(&condition, datalog::Solver::CARD_VAR),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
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
        let other = rules::active_player(events::Attack::PLAYER);
        assert_eq!(
            translate_active_player_of_controller(&other, datalog::Solver::CARD_VAR),
            Err(datalog::TranslationError::Untranslatable(other))
        );
    }
}
