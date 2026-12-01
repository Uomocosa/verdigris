use crate::terms;
use bevy::prelude::Component;

use crate::effects;
use crate::rules;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
}

impl From<terms::SharedZone> for Zone {
    fn from(_: terms::SharedZone) -> Self {
        Self::Stack
    }
}

#[rustfmt::skip]
impl PartialEq<terms::SharedZone> for Zone {
    fn eq(&self, other: &terms::SharedZone) -> bool { *self == Self::from(*other) }
}

#[rustfmt::skip]
impl Zone {
    #[must_use]
    pub fn of(self, player: impl Into<rules::Players>) -> effects::ZoneRef { effects::ZoneRef::from(self).of(player.into()) }
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::rules;
    use crate::terms::SharedZone;
    use crate::{BATTLEFIELD, STACK, YOU};

    use super::Zone;

    #[test]
    fn test_usage() {
        assert_eq!(
            BATTLEFIELD.of(YOU),
            effects::ZoneRef {
                zone: Zone::Battlefield,
                of: rules::Players::You,
            }
        );
    }

    #[test]
    fn shared_stack_converts_to_zone_stack() {
        assert_eq!(Zone::from(SharedZone::Stack), Zone::Stack);
        assert_eq!(Zone::Stack, STACK);
    }
}
