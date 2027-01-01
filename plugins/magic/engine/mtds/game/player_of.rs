use bevy::prelude::Entity;

use crate::game::Game;
use crate::player::Player;
use magic_vocabulary::terms;

pub fn player_of(game: &Game, handle: u32) -> Option<Player> {
    game.players.iter().find(|snapshot| snapshot.handle == handle).map(|snapshot| {
        Player::new(
            terms::PlayerId(Entity::from_bits(u64::from(snapshot.handle))),
            snapshot.life,
            snapshot.counters.clone(),
        )
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::basic::structs::PlayerSnapshot;
    use crate::game::Game;

    use super::player_of;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![PlayerSnapshot {
                handle: 4,
                life: 9,
                counters: vec![(magic_vocabulary::POISON, 10)],
            }],
            ..Game::default()
        };
        let player = player_of(&game, 4).unwrap();
        assert_eq!(*player.id, Entity::from_bits(4));
        assert_eq!(player.life(), 9);
        assert_eq!(player.counters(magic_vocabulary::POISON), 10);
        assert_eq!(player_of(&game, 99), None);
    }
}
