use bevy::prelude::Entity;

use crate::game::Game;
use crate::player::Player;
use magic_vocabulary::terms;

pub fn active_player(game: &Game) -> Option<Player> {
    if game.reads.is_some() && game.active_player.is_none() {
        let handle = game.read_active_player().ok().flatten()?;
        let snapshot =
            game.read_players().ok()?.into_iter().find(|snapshot| snapshot.handle == handle)?;
        Some(Player::new(
            terms::PlayerId(Entity::from_bits(u64::from(snapshot.handle))),
            snapshot.life,
            snapshot.counters,
        ))
    } else {
        game.active_player.and_then(|handle| game.player_of(handle))
    }
}

#[cfg(test)]
mod tests {
    use crate::basic::structs::PlayerSnapshot;
    use crate::game::Game;

    use super::active_player;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![PlayerSnapshot {
                handle: 2,
                life: 7,
                counters: Vec::new(),
            }],
            active_player: Some(2),
            ..Game::default()
        };
        assert_eq!(active_player(&game).map(|player| player.life()), Some(7));
        assert_eq!(active_player(&Game::default()), None);
    }
}
