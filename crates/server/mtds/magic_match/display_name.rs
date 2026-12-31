use bevy::prelude::Entity;

use crate::{BoardSnapshot, MagicMatch};

pub fn display_name(game: &MagicMatch, board: &BoardSnapshot, entity: Entity) -> String {
    let _ = game;
    board
        .players
        .iter()
        .flat_map(|player| {
            player
                .hand
                .iter()
                .chain(player.battlefield.iter())
                .chain(player.graveyard.iter())
                .chain(player.exile.iter())
                .chain(player.command_zone.iter())
        })
        .find(|card| card.entity == entity)
        .map_or_else(|| "card".to_owned(), |card| card.name().to_owned())
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::{GameFormat, MagicMatch};

    use super::display_name;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert_eq!(display_name(&game, &board, Entity::PLACEHOLDER), "card");
    }
}
