use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Default, Deref)]
pub struct All {
    pub cards: Vec<sdk::Card>,
}

#[atomic_delegates]
impl All {
    #[must_use]
    pub fn group_by<F: Fn(&sdk::Card, &sdk::Card) -> bool>(&self, same: F) -> sdk::Groups {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::{All, Card, Name};

    #[test]
    fn test_usage() {
        let controller = players::PlayerId(Entity::from_bits(2));
        let first = Card::new(Entity::from_bits(1), Name::default(), controller);
        let second = Card::new(Entity::from_bits(3), Name::default(), controller);
        let cards = All {
            cards: vec![first, second],
        };
        let groups = cards.group_by(|a, b| a.controller() == b.controller());
        assert_eq!(groups.groups.len(), 1);
        assert_eq!(groups.groups.first().map_or(0, Vec::len), 2);
    }
}
