use bevy::prelude::Entity;

use crate::rules;
use crate::zones;

pub fn is_on_stack(answers: &rules::Rules, entity: Entity) -> bool {
    let on_stack = answers
        .in_zone
        .get(entity)
        .is_ok_and(|in_zone| answers.zones.contains(zones::ZoneName::Stack, **in_zone));
    bevy::log::trace!(
        target: "verdigris::601.2a",
        ?entity,
        on_stack,
        "is the object on the stack"
    );
    on_stack
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::is_on_stack;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, LIGHTNING_BOLT]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [bolt_1, bolt_2] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt_1).targeting(p2)])?;
        let [on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(is_on_stack(&answers, *on_stack));
                assert!(!is_on_stack(&answers, *bolt_2));
                assert!(!is_on_stack(&answers, *p2));
            })
            .unwrap();
        Ok(())
    }
}
