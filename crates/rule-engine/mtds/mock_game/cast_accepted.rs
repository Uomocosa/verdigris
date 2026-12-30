use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::Entity;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::rust;
use crate::testing;

pub fn cast_accepted(
    game: &mut testing::MockGame,
    holder: players::PlayerId,
    spell: Entity,
    form: vocabulary::terms::CastForm,
) -> bool {
    game.app
        .world_mut()
        .run_system_once(move |answers: datalog::Answers| {
            rust::Evaluator::legal_in_form(
                &answers.rules,
                &events::Cast {
                    spell,
                    caster: holder,
                },
                form,
            ) && {
                let mut failures = datalog::TranslationFailures::default();
                datalog::Solver::recheck_cast_verdict(
                    &answers,
                    spell,
                    holder,
                    form,
                    rules::Legality::Legal,
                    &mut failures,
                ) == rules::Legality::Legal
            }
        })
        .is_ok_and(|outcome| outcome)
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::testing::*;
    use vocabulary::terms;

    use super::cast_accepted;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.app.update();
        assert!(cast_accepted(
            &mut game,
            p1.id,
            *bolt,
            terms::CastForm::Normal
        ));
        Ok(())
    }
}
