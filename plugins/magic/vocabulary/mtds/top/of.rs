use crate::logic;
use crate::terms;

pub fn of(top: logic::Top, zone: impl Into<terms::Zone>) -> logic::PutObjects {
    let logic::Top(count) = top;
    logic::PutObjects::TopOf {
        zone: zone.into(),
        count,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::LIBRARY;
    use crate::logic::{PutObjects, Top};
    use crate::terms;

    use super::of;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        assert_eq!(
            of(Top(2), LIBRARY.of(player)),
            PutObjects::TopOf {
                zone: LIBRARY.of(player).into(),
                count: 2,
            }
        );
    }
}
