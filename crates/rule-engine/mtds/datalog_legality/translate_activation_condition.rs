use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::terms::{ActivationLimit, PermanentActivation, Timing, Window};

use crate::legality;
use crate::rules;

pub fn translate_activation_condition(
    condition: &rules::Condition,
    holder: &rules::ArgRef,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let positive = |relation: frogmyr::Rel, terms: Vec<Term>| {
        vec![Literal::Pos(Atom {
            rel: relation,
            terms,
        })]
    };
    let card = Term::Var(legality::DatalogLegality::CARD_VAR);
    let ability = Term::Var(legality::DatalogLegality::ABILITY_VAR);
    match condition {
        rules::Condition::ActivationIsManaAbility(_) => Ok(positive(
            legality::DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
            vec![card, ability],
        )),
        rules::Condition::ActivationTiming(_, timing) => {
            let name = match timing {
                Timing::Instant => "Instant",
                Timing::Sorcery => "Sorcery",
            };
            Ok(positive(
                legality::DatalogLegality::ACTIVATION_TIMING,
                vec![card, ability, Term::Val(Value::Sym(name))],
            ))
        }
        rules::Condition::ActivationPermanentKind(_, kind) => {
            let name = match kind {
                PermanentActivation::Tap => "tap",
                PermanentActivation::Untap => "untap",
            };
            Ok(positive(
                legality::DatalogLegality::ACTIVATION_PERMANENT_KIND,
                vec![card, ability, Term::Val(Value::Sym(name))],
            ))
        }
        rules::Condition::ActivationLimitIs(_, limit) => {
            let name = match limit {
                ActivationLimit::Unlimited => {
                    return Err(legality::TranslationError::Untranslatable(
                        condition.clone(),
                    ));
                }
                ActivationLimit::OnceEachTurn => "once_each_turn",
                ActivationLimit::Once => "once",
            };
            Ok(positive(
                legality::DatalogLegality::ACTIVATION_LIMIT,
                vec![card, ability, Term::Val(Value::Sym(name))],
            ))
        }
        rules::Condition::ActivationWasUsed(_, window) => {
            let mut body = vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::DID_ACTIVATE,
                terms: vec![
                    Term::Var("T"),
                    Term::Var("S"),
                    card,
                    Term::Var("AP"),
                    ability,
                ],
            })];
            match window {
                Window::ThisTurn => body.push(Literal::Pos(Atom {
                    rel: legality::DatalogLegality::TURN_NUMBER,
                    terms: vec![Term::Var("T")],
                })),
                Window::Ever => {}
                Window::ThisCombat | Window::SinceBeginningOfYourLast(_) => {
                    return Err(legality::TranslationError::Untranslatable(
                        condition.clone(),
                    ));
                }
            }
            Ok(body)
        }
        rules::Condition::ControllerIs(reference) if reference == holder => Ok(positive(
            legality::DatalogLegality::CONTROLLER,
            vec![card, Term::Var(legality::DatalogLegality::PLAYER_VAR)],
        )),
        _ => Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use vocabulary::terms::ActivationLimit;

    use crate::events;
    use crate::legality;
    use crate::rules;

    use super::translate_activation_condition;

    #[test]
    fn test_usage() {
        let holder = rules::ArgRef::Arg(events::Activate::PLAYER);
        let unlimited = rules::Condition::ActivationLimitIs(
            events::Activate::ABILITY,
            ActivationLimit::Unlimited,
        );
        assert_eq!(
            translate_activation_condition(&unlimited, &holder),
            Err(legality::TranslationError::Untranslatable(unlimited))
        );
        let foreign =
            rules::Condition::ControllerIs(rules::ArgRef::Arg(events::Activate::PERMANENT));
        assert_eq!(
            translate_activation_condition(&foreign, &holder),
            Err(legality::TranslationError::Untranslatable(foreign))
        );
        let controller = rules::Condition::ControllerIs(holder);
        assert_eq!(
            translate_activation_condition(&controller, &holder),
            Ok(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            })])
        );
    }
}
