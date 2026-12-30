use bevy::prelude::Entity;

use crate::testing;
use crate::zones;

pub fn current_entity(game: &testing::MockGame, mut entity: Entity) -> Entity {
    for _ in 0..16 {
        match game.app.world().get::<zones::LeftZone>(entity) {
            Some(left) => entity = **left,
            None => break,
        }
    }
    entity
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::testing::*;

    use super::current_entity;

    #[test]
    fn test_usage() -> TestResult {
        let (game, [p1, ..]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        assert_eq!(current_entity(&game, *forest), *forest);
        Ok(())
    }
}
