use bevy::prelude::Entity;

use vocabulary::logic::CardDefinition;

use crate::players;
use crate::rules;

pub fn split_half_usable(answers: &rules::Rules, spell: Entity, caster: players::PlayerId) -> bool {
    answers.definitions.get(spell).is_ok_and(CardDefinition::is_split)
        && answers.normal_zone_permission(spell, caster)
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::rules;
    use crate::testing::ALIVE_WELL;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use bevy::ecs::system::RunSystemOnce;

    use super::split_half_usable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([ALIVE_WELL, GRIZZLY_BEARS]), P2]);
        let [alive_well] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(split_half_usable(&answers, *alive_well, p1.id));
                assert!(!split_half_usable(&answers, *bears, p1.id));
            })
            .unwrap();
        Ok(())
    }
}
