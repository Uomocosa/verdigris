use bevy::prelude::Entity;
use verdigris_rule_engine::cards::ManaSymbol;

use crate::{BoardSnapshot, MagicMatch};

pub fn spell_cost(
    game: &MagicMatch,
    board: &BoardSnapshot,
    seat: u32,
    spell: Entity,
) -> Option<Vec<ManaSymbol>> {
    let _ = game;
    let own = board.players.get(usize::try_from(seat).unwrap_or(0))?;
    own.hand
        .iter()
        .chain(own.graveyard.iter())
        .chain(own.battlefield.iter())
        .chain(own.command_zone.iter())
        .chain(own.exile.iter())
        .find(|card| card.entity == spell)
        .map(|card| card.cost_now.clone().unwrap_or_else(|| card.mana_cost()))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::{GameFormat, MagicMatch};

    use super::spell_cost;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert_eq!(spell_cost(&game, &board, 0, Entity::PLACEHOLDER), None);
    }
}
