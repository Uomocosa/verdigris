use bevy::prelude::Entity;

use crate::game::Game;
use crate::player::Player;
use magic_vocabulary::terms;

pub fn active_player(game: &Game) -> Option<Player> {
    let handle = game.read_active_player().ok().flatten()?;
    let snapshot =
        game.read_players().ok()?.into_iter().find(|snapshot| snapshot.handle == handle)?;
    Some(Player::new(
        terms::PlayerId(Entity::from_bits(u64::from(snapshot.handle))),
        snapshot.life,
        snapshot.counters,
    ))
}

#[cfg(test)]
mod tests {
    use crate::{FixedReads, Game, PlayerSnapshot};

    use super::active_player;

    #[test]
    fn test_usage() {
        let reads = FixedReads {
            players: vec![PlayerSnapshot {
                handle: 2,
                life: 7,
                counters: Vec::new(),
            }],
            active_player: Some(2),
            ..FixedReads::default()
        };
        let game = Game::default().borrowed(&reads);
        assert_eq!(active_player(&game).map(|player| player.life()), Some(7));
        assert_eq!(active_player(&Game::default()), None);
    }
}
