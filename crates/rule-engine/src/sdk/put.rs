use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct Put(pub sdk::PutObjects);

#[atomic_delegates]
impl Put {
    #[must_use]
    pub fn into(self, zone: sdk::ZoneDest) -> sdk::Outcome {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::prelude::{GRAVEYARD, LIBRARY, OWNER};
    use crate::sdk::{put, top};

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let outcome = put(top(5).of(LIBRARY.of(player))).into(GRAVEYARD.of(player));
        assert_eq!(outcome.actions.len(), 1);
        let cards = put(vec![Entity::PLACEHOLDER]).into(GRAVEYARD.of(OWNER));
        assert_eq!(cards.actions.len(), 1);
    }
}
