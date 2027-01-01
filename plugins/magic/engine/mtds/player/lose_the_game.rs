use crate::player::Player;
use magic_vocabulary::logic::{Action, Outcome};

pub fn lose_the_game(player: &Player) -> Outcome {
    Outcome {
        actions: vec![Action::lose_game(player.id)],
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::player::Player;
    use magic_vocabulary::logic::Action;
    use magic_vocabulary::terms;

    use super::lose_the_game;

    #[test]
    fn test_usage() {
        let player = Player::new(terms::PlayerId(Entity::from_bits(1)), 20, Vec::new());
        assert_eq!(
            lose_the_game(&player).actions,
            vec![Action::lose_game(player.id)]
        );
    }
}
