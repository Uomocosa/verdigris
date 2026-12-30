use bevy::prelude::Entity;

use crate::cards;
use crate::rules;

pub fn form_of(answers: &rules::Rules, entity: Entity) -> magic_vocabulary::terms::CastForm {
    answers
        .entities
        .get(entity)
        .ok()
        .and_then(|found| found.get::<cards::Prototyped>())
        .copied()
        .map(|prototyped| magic_vocabulary::terms::CastForm::Prototype(*prototyped))
        .or_else(|| {
            answers
                .entities
                .get(entity)
                .ok()
                .and_then(|found| found.get::<cards::Bestowed>())
                .copied()
                .map(|bestowed| magic_vocabulary::terms::CastForm::Bestowed(*bestowed))
        })
        .or_else(|| {
            answers
                .entities
                .get(entity)
                .ok()
                .and_then(|found| found.get::<cards::SplitCast>())
                .copied()
                .map(|split| *split)
        })
        .unwrap_or_else(|| {
            if answers.is_on_stack(entity) {
                answers.announced_form(entity)
            } else {
                magic_vocabulary::terms::CastForm::default()
            }
        })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::rules;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::form_of;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    form_of(&answers, *bolt),
                    magic_vocabulary::terms::CastForm::Normal,
                    "601.2a: a card off the stack with no cast state is cast as printed"
                );
            })
            .unwrap();
        Ok(())
    }
}
