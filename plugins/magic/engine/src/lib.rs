extern crate self as magic_engine;

#[path = "__basic__/mod.rs"]
mod basic;
mod each;
mod fixed_reads;
mod game;
#[path = "../mtds/mod.rs"]
mod mtds;
mod object;
mod player;
pub mod prelude;
#[path = "__traits__/mod.rs"]
pub mod traits;

pub use basic::enums::{GameAnswer, GameQuestion};
pub use basic::structs::{ObjectSnapshot, PlayerSnapshot};
pub use each::Each;
pub use fixed_reads::FixedReads;
pub use game::Game;
pub use magic_vocabulary::logic::Filter;
pub use object::Object;
pub use player::Player;

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::terms;

    use super::{Game, Player};

    #[test]
    fn test_usage() {
        let game = Game::default();
        assert_eq!(game.active_player(), None);
        let player = Player::new(terms::PlayerId(Entity::from_bits(1)), 20, Vec::new());
        assert_eq!(player.life(), 20);
    }
}
