use bevy::prelude::{Commands, Entity};

use crate::cards;
use crate::players;

pub fn mark_attacking(
    commands: &mut Commands,
    created: &[Entity],
    attacking: Option<players::PlayerId>,
) {
    if let Some(player) = attacking {
        for token in created {
            commands.entity(*token).insert(cards::Attacking(player));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::cards;
    use crate::testing::*;

    use super::mark_attacking;

    #[test]
    fn test_usage() {
        let (mut game, [_, p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |mut commands: bevy::prelude::Commands| {
                let token = commands.spawn_empty().id();
                mark_attacking(&mut commands, &[token], Some(p2.id));
            })
            .unwrap();
        let attackers: Vec<_> = game.with_query::<&cards::Attacking, _>(|found| {
            found.iter().map(|attacking| **attacking).collect()
        });
        assert_eq!(attackers, vec![p2.id], "the marked token attacks p2");
    }
}
