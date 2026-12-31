use crate::logic;
use crate::terms;

pub fn newest(all: &logic::All) -> Vec<terms::Card> {
    let latest = all.cards.iter().filter_map(terms::Card::world_since).max();
    latest.map_or_else(
        || {
            if all.cards.len() == 1 {
                all.cards.clone()
            } else {
                Vec::new()
            }
        },
        |latest| {
            let newest: Vec<terms::Card> = all
                .cards
                .iter()
                .filter(|card| card.world_since() == Some(latest))
                .cloned()
                .collect();
            if newest.len() == 1 {
                newest
            } else {
                Vec::new()
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::All;
    use crate::terms::{Card, Name, PlayerId};

    use super::newest;

    #[test]
    fn test_usage() {
        let controller = PlayerId(Entity::from_bits(9));
        let card = |bits: u64, world_since: Option<u64>| {
            Card::new(
                Entity::from_bits(bits),
                Name::default(),
                controller,
                world_since,
            )
        };
        let worlds = All {
            cards: vec![card(1, Some(3)), card(2, Some(9)), card(3, Some(5))],
        };
        assert_eq!(newest(&worlds), vec![card(2, Some(9))]);
        let tied = All {
            cards: vec![card(1, Some(9)), card(2, Some(9))],
        };
        assert_eq!(
            newest(&tied),
            Vec::<Card>::new(),
            "a tie for the newest: there is none"
        );
        let timeless = All {
            cards: vec![card(1, None), card(2, None)],
        };
        assert_eq!(newest(&timeless), Vec::<Card>::new());
        let alone = All {
            cards: vec![card(1, None)],
        };
        assert_eq!(
            newest(&alone),
            vec![card(1, None)],
            "one alone is the newest"
        );
    }
}
