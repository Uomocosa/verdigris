use bevy::prelude::Entity;

use crate::game::Game;
use magic_vocabulary::terms;

pub fn players_in_apnap_order(game: &Game) -> Vec<terms::PlayerId> {
    let Some(active) = game.active_player else {
        return Vec::new();
    };
    let Some(start) = game.players.iter().position(|snapshot| snapshot.handle == active) else {
        return Vec::new();
    };
    game.players
        .iter()
        .cycle()
        .skip(start)
        .take(game.players.len())
        .map(|snapshot| terms::PlayerId(Entity::from_bits(u64::from(snapshot.handle))))
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::basic::structs::PlayerSnapshot;
    use crate::game::Game;
    use magic_vocabulary::terms;

    use super::players_in_apnap_order;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![
                PlayerSnapshot {
                    handle: 1,
                    life: 20,
                    counters: Vec::new(),
                },
                PlayerSnapshot {
                    handle: 2,
                    life: 20,
                    counters: Vec::new(),
                },
                PlayerSnapshot {
                    handle: 3,
                    life: 20,
                    counters: Vec::new(),
                },
            ],
            active_player: Some(2),
            ..Game::default()
        };
        assert_eq!(
            players_in_apnap_order(&game),
            vec![
                terms::PlayerId(Entity::from_bits(2)),
                terms::PlayerId(Entity::from_bits(3)),
                terms::PlayerId(Entity::from_bits(1)),
            ]
        );
        assert_eq!(players_in_apnap_order(&Game::default()).len(), 0);
    }
}
