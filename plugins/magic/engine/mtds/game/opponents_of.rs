use bevy::prelude::Entity;

use crate::game::Game;
use magic_vocabulary::terms;

pub fn opponents_of(game: &Game, player: terms::PlayerId) -> Vec<terms::PlayerId> {
    game.players
        .iter()
        .filter(|snapshot| u64::from(snapshot.handle) != player.to_bits())
        .map(|snapshot| terms::PlayerId(Entity::from_bits(u64::from(snapshot.handle))))
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::basic::structs::PlayerSnapshot;
    use crate::game::Game;
    use magic_vocabulary::terms;

    use super::opponents_of;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![
                PlayerSnapshot {
                    handle: 1,
                    life: 20,
                },
                PlayerSnapshot {
                    handle: 2,
                    life: 20,
                },
            ],
            ..Game::default()
        };
        assert_eq!(
            opponents_of(&game, terms::PlayerId(Entity::from_bits(1))),
            vec![terms::PlayerId(Entity::from_bits(2))]
        );
    }
}
