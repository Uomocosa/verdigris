pub use crate::game::Game;
pub use crate::player::Player;
pub use magic_vocabulary::prelude::*;

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::terms;

    use super::{Game, Player};

    #[test]
    fn test_usage() {
        let game = Game::default();
        assert_eq!(game.priority_holder(), None);
        let player = Player::new(terms::PlayerId(Entity::from_bits(2)), 7, Vec::new());
        assert_eq!(player.life(), 7);
    }
}
