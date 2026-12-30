use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// The CR 701.24 shuffle action. An `Attempt` announces the shuffle; the `Did` says the zone
/// was shuffled (701.24e: even a library of zero or one cards).
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Shuffle {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    /// The source of the spell or ability whose resolution performs the shuffle.
    #[arg]
    pub source: Entity,
    /// The zone being shuffled, as the effect names it (for example 702.29e “your library”).
    pub zone: terms::Zone,
}

impl Event for Shuffle {
    const ID: terms::EventId = terms::EventId("701.24/shuffle");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::LIBRARY;
    use crate::YOU;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Shuffle;

    #[test]
    fn shuffle_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Shuffle {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            zone: LIBRARY.of(YOU).into(),
        };
        assert_eq!(
            event.arg(Shuffle::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Shuffle::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Shuffle::ID, terms::EventId("701.24/shuffle"));
        assert_eq!(Shuffle::HOLDER, terms::ArgRef::Arg(Shuffle::PLAYER));
    }
}
