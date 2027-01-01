use std::cell::RefCell;
use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::plugins;

pub struct SnapshotReads<'w, 's> {
    pub(crate) snapshot: plugins::GameSnapshot<'w, 's>,
    pub(crate) by_entity: RefCell<HashMap<Entity, u32>>,
    pub(crate) by_handle: RefCell<HashMap<u32, Entity>>,
    pub(crate) next_handle: RefCell<u32>,
}

impl<'w, 's> SnapshotReads<'w, 's> {
    #[must_use]
    pub fn new(snapshot: plugins::GameSnapshot<'w, 's>) -> Self {
        Self {
            snapshot,
            by_entity: RefCell::new(HashMap::new()),
            by_handle: RefCell::new(HashMap::new()),
            next_handle: RefCell::new(1),
        }
    }
}

impl magic_engine::traits::engine_reads::EngineReads for SnapshotReads<'_, '_> {
    fn read_players(
        &self,
    ) -> Result<Vec<magic_engine::PlayerSnapshot>, verdigris_plugin::ReadError> {
        let mut issue = |entity: Entity| self.handle_for(entity);
        Ok(self.snapshot.read_players(&mut issue))
    }

    fn read_all(
        &self,
        filter: magic_vocabulary::logic::Filter,
    ) -> Result<Vec<magic_engine::ObjectSnapshot>, verdigris_plugin::ReadError> {
        let mut issue = |entity: Entity| self.handle_for(entity);
        self.snapshot.read_all(&filter, &mut issue).inspect_err(|error| {
            bevy::log::error!(target: "verdigris::plugin", "built-in rule: {error}");
        })
    }

    fn read_active_player(&self) -> Result<Option<u32>, verdigris_plugin::ReadError> {
        let mut issue = |entity: Entity| self.handle_for(entity);
        Ok(self.snapshot.read_active_player(&mut issue))
    }
}

#[atomic_delegates]
impl SnapshotReads<'_, '_> {
    pub(crate) fn handle_for(&self, entity: Entity) -> u32 {}
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::plugins;
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(|snapshot: plugins::GameSnapshot<'_, '_>| {
                let reads = plugins::SnapshotReads::new(snapshot);
                let first = reads.handle_for(Entity::from_bits(10));
                assert_eq!(reads.handle_for(Entity::from_bits(10)), first);
                assert_ne!(reads.handle_for(Entity::from_bits(11)), first);
            })
            .unwrap();
    }
}
