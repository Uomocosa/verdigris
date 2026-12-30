use crate::sdk;

pub const fn of(top: sdk::Top, zone: sdk::ZoneDest) -> sdk::PutObjects {
    let sdk::Top(count) = top;
    sdk::PutObjects::TopOf { zone, count }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::prelude::LIBRARY;
    use crate::sdk::{PutObjects, Top};

    use super::of;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        assert_eq!(
            of(Top(2), LIBRARY.of(player)),
            PutObjects::TopOf {
                zone: LIBRARY.of(player),
                count: 2,
            }
        );
    }
}
