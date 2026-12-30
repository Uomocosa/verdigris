use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Default, Deref)]
pub struct Groups {
    pub groups: Vec<Vec<sdk::Card>>,
}

#[atomic_delegates]
impl Groups {
    #[must_use]
    pub fn except(self, kept: &[sdk::Card]) -> sdk::All {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::{Card, Groups, Name};

    #[test]
    fn test_usage() {
        let controller = players::PlayerId(Entity::from_bits(2));
        let kept_card = Card::new(Entity::from_bits(1), Name::default(), controller);
        let other = Card::new(Entity::from_bits(3), Name::default(), controller);
        let groups = Groups {
            groups: vec![vec![kept_card.clone(), other.clone()]],
        };
        assert_eq!(
            groups.except(&[kept_card]),
            crate::sdk::All { cards: vec![other] }
        );
    }
}
