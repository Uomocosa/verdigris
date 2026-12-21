use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::logic::event::Event;
use crate::terms;

/// 702.95b
///
/// A creature becomes “paired” with another as the result of a soulbond ability.
/// Abilities may refer to a paired creature, the creature another creature is paired with, or
/// whether a creature is paired. An “unpaired” creature is one that is not paired.
///
/// `player` is the controller of the soulbond ability when it resolves (702.95c): control of
/// either creature can change afterwards, so it cannot be read from the creatures then.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Pair {
    #[arg]
    pub object: Entity,
    #[arg]
    pub partner: Entity,
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Pair {
    const ID: terms::EventId = terms::EventId("702.95b/pair");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events::Pair;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use crate::terms::EventId;

    #[test]
    fn test_usage() {
        let wolfir = Entity::from_raw_u32(1).unwrap();
        let bears = Entity::from_raw_u32(2).unwrap();
        let player = Entity::from_raw_u32(3).unwrap();
        let paired = Pair {
            object: wolfir,
            partner: bears,
            player: terms::PlayerId(player),
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            paired.arg(Pair::OBJECT),
            Some(crate::logic::ArgValue::Entity(wolfir))
        );
        assert_eq!(
            paired.arg(Pair::PARTNER),
            Some(crate::logic::ArgValue::Entity(bears))
        );
        assert_eq!(Pair::ID, EventId("702.95b/pair"));
        assert_eq!(Pair::HOLDER, terms::ArgRef::Arg(Pair::OBJECT));
    }
}
