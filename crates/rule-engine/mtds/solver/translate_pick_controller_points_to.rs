use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::cards;
use crate::datalog;
use crate::events;
use crate::rules;

pub fn translate_pick_controller_points_to(
    answers: &rules::Rules,
    reference: rules::ArgRef,
    context: events::AbilityContext,
) -> Result<Vec<Vec<Literal>>, datalog::TranslationError> {
    let controller = match answers.resolve(reference, &context) {
        Some(rules::ArgValue::Entity(found)) => Some(found),
        Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
        Some(rules::ArgValue::Player(player)) => Some(*player),
        _ => None,
    };
    controller.map_or_else(
        || {
            Err(datalog::TranslationError::Untranslatable(
                rules::Condition::PointsTo(
                    rules::ComponentRef::relation::<cards::Controller>(),
                    reference,
                ),
            ))
        },
        |controller| {
            Ok(vec![vec![Literal::Pos(Atom {
                rel: datalog::Solver::CONTROLLER,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Val(Value::Entity(controller.to_bits())),
                ],
            })]])
        },
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::translate_pick_controller_points_to;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_controller_points_to(
                    &answers.rules,
                    events::AbilityContext::SPELL_OR_ABILITY.controller(),
                    context,
                ),
                Ok(vec![vec![Literal::Pos(Atom {
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Val(Value::Entity(p1.id.to_bits())),
                    ],
                })]]),
                "702.39a: the controller reference grounds the context's controller"
            );
            let ungrounded = events::AbilityContext {
                spell_or_ability: Entity::PLACEHOLDER,
            };
            assert_eq!(
                translate_pick_controller_points_to(
                    &answers.rules,
                    events::AbilityContext::SPELL_OR_ABILITY.controller(),
                    ungrounded,
                ),
                Err(datalog::TranslationError::Untranslatable(
                    rules::points_to::<cards::Controller>(
                        events::AbilityContext::SPELL_OR_ABILITY.controller()
                    )
                )),
                "an ungrounded controller reference is untranslatable, never silently true"
            );
        })
        .unwrap();
        Ok(())
    }
}
