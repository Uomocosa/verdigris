use crate::plugins;
use bevy::prelude::Entity;

pub fn read_players<F>(
    snapshot: &plugins::GameSnapshot,
    handle_for: &mut F,
) -> Vec<magic_engine::PlayerSnapshot>
where
    F: FnMut(Entity) -> u32,
{
    let mut players = Vec::new();
    for view in snapshot.players.still_in_the_game() {
        let mut counters: Vec<(magic_vocabulary::terms::CounterId, u32)> = snapshot
            .counters
            .get(*view.id)
            .map_or_default(|held| held.iter().map(|(kind, amount)| (*kind, *amount)).collect());
        counters.sort_by(|(left_kind, _), (right_kind, _)| str::cmp(left_kind, right_kind));
        players.push(magic_engine::PlayerSnapshot {
            handle: handle_for(*view.id),
            life: view.life(),
            counters,
        });
    }
    players
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::plugins::GameSnapshot;
    use crate::testing::*;

    use super::read_players;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.life(7), P2]);
        game.app
            .world_mut()
            .run_system_once(|snapshot: GameSnapshot| {
                let mut next = 1_u32;
                let players = read_players(&snapshot, &mut |_entity: Entity| {
                    let handle = next;
                    next += 1;
                    handle
                });
                assert_eq!(players.len(), 2);
                assert!(players.iter().any(|player| player.life == 7));
            })
            .unwrap();
    }
}
