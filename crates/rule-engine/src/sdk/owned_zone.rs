use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::sdk;
use crate::zones;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct OwnedZone(pub zones::ZoneName);

#[atomic_delegates]
impl OwnedZone {
    #[must_use]
    pub fn of(self, owner: impl Into<sdk::ZoneOwner>) -> sdk::ZoneDest {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::OwnedZone;
    use crate::zones;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let dest = OwnedZone(zones::ZoneName::Library).of(player);
        assert_eq!(dest.kind, zones::ZoneName::Library);
        assert_eq!(dest.owner, crate::sdk::ZoneOwner::Player(player));
    }
}
