use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::legality;
use crate::rules;

pub fn translate_active_player_of_controller(
    condition: &rules::Condition,
    subject: &'static str,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let rules::Condition::ActivePlayer(rules::ArgRef::ControllerOf(_)) = condition else {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    };
    Ok(vec![
        Literal::Pos(Atom {
            rel: legality::DatalogLegality::CONTROLLER,
            terms: vec![
                Term::Var(subject),
                Term::Var(legality::DatalogLegality::CONTROLLER_VAR),
            ],
        }),
        Literal::Pos(Atom {
            rel: legality::DatalogLegality::ACTIVE,
            terms: vec![Term::Var(legality::DatalogLegality::CONTROLLER_VAR)],
        }),
    ])
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use crate::rules;

    use super::translate_active_player_of_controller;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        let condition = rules::active_player(events::Attack::ATTACKER.controller());
        assert_eq!(
            translate_active_player_of_controller(&condition, legality::DatalogLegality::CARD_VAR),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CONTROLLER,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::CONTROLLER_VAR),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::ACTIVE,
                    terms: vec![Term::Var(legality::DatalogLegality::CONTROLLER_VAR)],
                }),
            ])
        );
        let other = rules::active_player(events::Attack::PLAYER);
        assert_eq!(
            translate_active_player_of_controller(&other, legality::DatalogLegality::CARD_VAR),
            Err(legality::TranslationError::Untranslatable(other))
        );
    }
}
