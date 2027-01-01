use crate::plugins;
use bevy::prelude::Entity;

pub fn read_active_player<F>(snapshot: &plugins::GameSnapshot, handle_for: &mut F) -> Option<u32>
where
    F: FnMut(Entity) -> u32,
{
    let state = snapshot.turn_state.single_inner().ok();
    state.and_then(|state| {
        snapshot
            .players
            .is_still_in_the_game(state.turn.active)
            .then(|| handle_for(*state.turn.active))
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::plugins::GameSnapshot;
    use crate::testing::*;

    use super::read_active_player;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.active(), P2]);
        game.app
            .world_mut()
            .run_system_once(|snapshot: GameSnapshot| {
                let state = snapshot.turn_state.single_inner().expect("the turn state");
                let active = state.turn.active;
                let found = read_active_player(&snapshot, &mut |entity: Entity| {
                    u32::try_from(entity.to_bits()).unwrap_or_default()
                });
                assert_eq!(
                    found,
                    Some(u32::try_from(active.to_bits()).unwrap_or_default())
                );
            })
            .unwrap();
    }
}
