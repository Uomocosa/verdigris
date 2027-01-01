extern crate self as magic_engine;

#[path = "__basic__/mod.rs"]
mod basic;
mod game;
#[path = "../mtds/mod.rs"]
mod mtds;
mod player;
pub mod prelude;
#[path = "__traits__/mod.rs"]
pub mod traits;

pub use basic::structs::{Permanent, PlayerSnapshot};
pub use game::Game;
pub use player::Player;

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::terms;

    use super::{Game, Player};

    #[test]
    fn test_usage() {
        let game = Game::default();
        assert_eq!(game.players.len(), 0);
        let player = Player::new(terms::PlayerId(Entity::from_bits(1)), 20, Vec::new());
        assert_eq!(player.life(), 20);
    }
}
