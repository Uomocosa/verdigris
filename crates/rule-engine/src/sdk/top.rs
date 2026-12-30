use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::sdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Top(pub u32);

#[atomic_delegates]
impl Top {
    #[must_use]
    pub fn of(self, zone: sdk::ZoneDest) -> sdk::PutObjects {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::prelude::LIBRARY;
    use crate::sdk::{PutObjects, top};

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        assert_eq!(
            top(3).of(LIBRARY.of(player)),
            PutObjects::TopOf {
                zone: LIBRARY.of(player),
                count: 3,
            }
        );
    }
}
