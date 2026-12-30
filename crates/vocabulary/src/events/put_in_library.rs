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
pub struct PutInLibrary {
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
    /// 401.4: the specific position in the library, “on top of” or “on the bottom of”.
    pub position: terms::LibraryPosition,
}

impl Event for PutInLibrary {
    const ID: terms::EventId = terms::EventId("401.4/put-in-library");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::LIBRARY;
    use crate::YOU;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::PutInLibrary;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = PutInLibrary {
            player,
            cause: terms::EventId("401.4/put-in-library"),
            source: Entity::PLACEHOLDER,
            zone: LIBRARY.of(YOU).into(),
            objects: Vec::new(),
            random_order: true,
            position: terms::LibraryPosition::Top,
        };
        assert_eq!(
            event.arg(PutInLibrary::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(PutInLibrary::CAUSE),
            Some(crate::logic::ArgValue::Event(terms::EventId(
                "401.4/put-in-library"
            )))
        );
        assert_eq!(PutInLibrary::ID, terms::EventId("401.4/put-in-library"));
        assert_eq!(
            PutInLibrary::HOLDER,
            terms::ArgRef::Arg(PutInLibrary::PLAYER)
        );
    }
}
