use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 701.3d
///
/// To “unattach” an Equipment from a creature means to move it away from that creature so
/// the Equipment is on the battlefield but is not equipping anything. It should no longer be
/// physically touching any creature. If an Aura, Equipment, or Fortification that was attached to
/// an object or player ceases to be attached to it, that counts as “becoming unattached [from that
/// object or player]”; this includes if that Aura, Equipment, or Fortification leaves the
/// battlefield, the object leaves the zone it was in, or that player leaves the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Detach {
    #[arg]
    pub object: Entity,
    #[arg]
    pub target: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Detach {
    const ID: terms::EventId = terms::EventId("701.3d/detach");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

#[cfg(test)]
mod tests {
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    use super::Detach;

    #[test]
    fn test_usage() {
        assert_eq!(
            Detach::args(),
            &[Detach::OBJECT, Detach::TARGET, Detach::CAUSE]
        );
        let detach = Detach {
            object: Entity::from_raw_u32(1).unwrap(),
            target: Entity::from_raw_u32(2).unwrap(),
            cause: terms::EventId("702.151a/unattach"),
        };
        assert_eq!(detach.object, Entity::from_raw_u32(1).unwrap());
        assert_eq!(detach.target, Entity::from_raw_u32(2).unwrap());
    }
}
