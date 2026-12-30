use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 702.179b
///
/// Players do not have speed until a rule or effect sets their speed to a specific value.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Speed {
    pub value: u32,
    pub turn_of_last_trigger: u32,
}

impl logic::ComponentIdentity for Speed {
    const ID: terms::ComponentId = terms::ComponentId("speed");
}

#[cfg(test)]
mod tests {
    use super::Speed;

    #[test]
    fn test_usage() {
        let speed = Speed {
            value: 3,
            turn_of_last_trigger: 7,
        };
        assert_eq!(speed.value, 3);
        assert_eq!(speed.turn_of_last_trigger, 7);
    }
}
