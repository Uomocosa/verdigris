use bevy::prelude::Entity;

use crate::REVEALED_COMPANION;
use crate::cards;
use crate::testing;

pub fn revealed_companion(game: &testing::MockGame) -> Option<Entity> {
    game.app.world().iter_entities().find_map(|entity| {
        entity
            .get::<cards::Designations>()
            .is_some_and(|held| held.contains(REVEALED_COMPANION))
            .then_some(entity.id())
    })
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    use super::revealed_companion;

    #[test]
    fn test_usage() {
        let (game, [_p1, _p2]) =
            MockGame::new([P1.companion(KAHEERA_THE_ORPHANGUARD).empty_library(), P2]);
        assert!(revealed_companion(&game).is_some());
        let (game, [_p1, _p2]) = MockGame::new([P1, P2]);
        assert!(revealed_companion(&game).is_none());
    }
}
