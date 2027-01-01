use bevy::prelude::Entity;

use crate::plugins;

pub fn handle_for(reads: &plugins::SnapshotReads, entity: Entity) -> u32 {
    if let Some(handle) = reads.by_entity.borrow().get(&entity) {
        return *handle;
    }
    let handle = *reads.next_handle.borrow();
    *reads.next_handle.borrow_mut() = handle.saturating_add(1);
    reads.by_entity.borrow_mut().insert(entity, handle);
    reads.by_handle.borrow_mut().insert(handle, entity);
    handle
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{App, Entity};

    use crate::plugins::{GameSnapshot, SnapshotReads};
    use crate::testing::*;

    use super::handle_for;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        let app: &mut App = &mut game.app;
        app.world_mut()
            .run_system_once(|snapshot: GameSnapshot| {
                let reads = SnapshotReads::new(snapshot);
                let first = handle_for(&reads, Entity::from_bits(10));
                assert_eq!(handle_for(&reads, Entity::from_bits(10)), first);
                assert_ne!(handle_for(&reads, Entity::from_bits(11)), first);
            })
            .unwrap();
    }
}
