use bevy::prelude::Entity;

use crate::game::Game;
use magic_vocabulary::logic::{All, Filter};
use magic_vocabulary::terms;

pub fn all(game: &Game, filter: Filter) -> All {
    let cards = game
        .read_all(filter)
        .unwrap_or_default()
        .into_iter()
        .map(|found| {
            let names = found.names.into_iter().filter(|name| !name.is_empty()).collect();
            terms::Card::new(
                Entity::from_bits(u64::from(found.handle)),
                terms::Name { names },
                terms::PlayerId(Entity::from_bits(u64::from(found.controller))),
                found.world_since,
            )
        })
        .collect();
    All { cards }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::prelude::creature;

    use crate::{FixedReads, Game, ObjectSnapshot};

    use super::all;

    #[test]
    fn test_usage() {
        let reads = FixedReads {
            objects: vec![ObjectSnapshot {
                handle: 10,
                names: Vec::new(),
                controller: 1,
                toughness: Some(2),
                loyalty: None,
                world_since: None,
                tapped: false,
            }],
            ..FixedReads::default()
        };
        let game = Game::default().borrowed(&reads);
        assert_eq!(all(&game, creature()).len(), 1);
        assert_eq!(all(&Game::default(), creature()).len(), 0);
    }
}
