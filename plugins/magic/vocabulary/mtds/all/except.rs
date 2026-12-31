use crate::logic;
use crate::terms;

pub fn except(all: logic::All, kept: &[terms::Card]) -> logic::All {
    logic::All {
        cards: all.cards.into_iter().filter(|card| !kept.contains(card)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::All;
    use crate::terms::{Card, Name, PlayerId};

    use super::except;

    #[test]
    fn test_usage() {
        let controller = PlayerId(Entity::from_bits(2));
        let kept = Card::new(Entity::from_bits(1), Name::default(), controller, Some(9));
        let other = Card::new(Entity::from_bits(3), Name::default(), controller, Some(3));
        let all = All {
            cards: vec![other.clone(), kept.clone()],
        };
        assert_eq!(except(all, &[kept]).cards, vec![other]);
    }
}
