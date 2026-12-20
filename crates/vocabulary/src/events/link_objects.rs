use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::logic::event::Event;
use crate::terms;

/// 607.2a
///
/// If an object has an activated or triggered ability printed on it that instructs a player to
/// exile one or more cards and an ability printed on it that refers either to “the exiled cards” or
/// to cards “exiled with [this object],” these abilities are linked. The second ability refers only
/// to cards in the exile zone that were put there as a result of an instruction to exile them in
/// the first ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LinkObjects {
    #[arg]
    pub object: Entity,
    #[arg]
    pub to: Entity,
    pub designation: terms::Designation,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for LinkObjects {
    const ID: terms::EventId = terms::EventId("607.2a/link-objects");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::EXILED;
    use crate::events::LinkObjects;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use crate::terms::EventId;

    #[test]
    fn test_usage() {
        let journey = Entity::from_raw_u32(1).unwrap();
        let bears = Entity::from_raw_u32(2).unwrap();
        let linked = LinkObjects {
            object: bears,
            to: journey,
            designation: EXILED,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            linked.arg(LinkObjects::OBJECT),
            Some(crate::logic::ArgValue::Entity(bears))
        );
        assert_eq!(
            linked.arg(LinkObjects::TO),
            Some(crate::logic::ArgValue::Entity(journey))
        );
        assert_eq!(LinkObjects::ID, EventId("607.2a/link-objects"));
        assert_eq!(LinkObjects::HOLDER, terms::ArgRef::Arg(LinkObjects::OBJECT));
    }
}
