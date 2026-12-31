use bevy::prelude::Entity;

use crate::{BoardSnapshot, MagicMatch};

pub fn thing_name(game: &MagicMatch, board: &BoardSnapshot, entity: Entity) -> String {
    for (index, player) in board.players.iter().enumerate() {
        if player.id == entity {
            return format!("player {}", index.saturating_add(1));
        }
    }
    if let Some(item) = board.stack.iter().find(|item| item.entity == entity) {
        return item.name.clone().unwrap_or_else(|| "spell on the stack".to_owned());
    }
    game.display_name(board, entity)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::{GameFormat, MagicMatch};

    use super::thing_name;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert_eq!(thing_name(&game, &board, Entity::PLACEHOLDER), "card");
    }
}
