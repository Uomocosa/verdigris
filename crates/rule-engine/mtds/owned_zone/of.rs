use crate::sdk;

pub fn of(zone: sdk::OwnedZone, owner: impl Into<sdk::ZoneOwner>) -> sdk::ZoneDest {
    sdk::ZoneDest {
        kind: *zone,
        owner: owner.into(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::prelude::{LIBRARY, OWNER};
    use crate::sdk::{ZoneDest, ZoneOwner};
    use crate::zones;

    use super::of;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        assert_eq!(
            of(LIBRARY, player),
            ZoneDest {
                kind: zones::ZoneName::Library,
                owner: ZoneOwner::Player(player),
            }
        );
        assert_eq!(
            of(LIBRARY, OWNER),
            ZoneDest {
                kind: zones::ZoneName::Library,
                owner: ZoneOwner::Owners,
            }
        );
    }
}
