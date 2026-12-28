use bevy::ecs::system::SystemParam;
use bevy::prelude::{Entity, Query};
use derive_more::Deref;

use crate::zones;

#[derive(Clone, Copy, SystemParam, Deref)]
pub struct LeftZoneLookup<'w, 's>(Query<'w, 's, &'static zones::LeftZone>);

impl LeftZoneLookup<'_, '_> {
    #[must_use]
    pub fn current(&self, mut card: Entity) -> Entity {
        while let Ok(next) = self.get(card) {
            card = **next;
        }
        card
    }

    #[must_use]
    pub fn chain_contains(&self, mut card: Entity, target: Entity) -> bool {
        while card != target {
            match self.get(card) {
                Ok(previous) => card = **previous,
                Err(_) => return false,
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::testing::*;

    use super::LeftZoneLookup;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _]) = MockGame::new([P1, P2]);
        let other = Entity::from_raw_u32(1).unwrap();
        game.app
            .world_mut()
            .run_system_once(move |left: LeftZoneLookup| {
                assert_eq!(left.current(other), other);
                assert!(left.chain_contains(other, other));
                assert!(!left.chain_contains(other, Entity::PLACEHOLDER));
            })
            .unwrap();
    }
}
