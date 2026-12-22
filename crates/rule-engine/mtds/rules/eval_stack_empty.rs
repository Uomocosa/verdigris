use crate::STACK;
use crate::rules;

pub fn eval_stack_empty(answers: &rules::Rules) -> bool {
    answers
        .zones
        .find(STACK, None)
        .is_none_or(|stack| !answers.in_zone.iter().any(|in_zone| **in_zone == stack))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::eval_stack_empty;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_stack_empty(&answers), "nothing on the stack yet");
            })
            .unwrap();
        game.play([p1.cast(bolt).targeting(p2)])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!eval_stack_empty(&answers), "the bolt is on the stack");
            })
            .unwrap();
        Ok(())
    }
}
