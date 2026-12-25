use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// 401.4: an effect puts cards “in a specific position in a library”.
///
/// An `Attempt` announces the put; the `Did` carries the cards put, in the order they were
/// put. With `random_order` (702.75a “in a random order”) the objects are shuffled first,
/// through the seeded `GameRng` (701.24a).
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct PutOnBottom {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    /// The source of the spell or ability whose resolution puts the cards.
    #[arg]
    pub source: Entity,
    pub zone: terms::Zone,
    pub objects: Vec<Entity>,
    pub random_order: bool,
}

impl Event for PutOnBottom {
    const ID: terms::EventId = terms::EventId("401.4/put-on-bottom");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::LIBRARY;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::PutOnBottom;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = PutOnBottom {
            player,
            cause: terms::EventId("401.4/put-on-bottom"),
            source: Entity::PLACEHOLDER,
            zone: LIBRARY.of(terms::arg_ref::YOU),
            objects: Vec::new(),
            random_order: true,
        };
        assert_eq!(
            event.arg(PutOnBottom::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(PutOnBottom::CAUSE),
            Some(crate::logic::ArgValue::Event(terms::EventId(
                "401.4/put-on-bottom"
            )))
        );
        assert_eq!(PutOnBottom::ID, terms::EventId("401.4/put-on-bottom"));
        assert_eq!(PutOnBottom::HOLDER, terms::ArgRef::Arg(PutOnBottom::PLAYER));
    }
}
