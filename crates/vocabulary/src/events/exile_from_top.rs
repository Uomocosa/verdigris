use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// 701.13a To exile an object, move it to the exile zone from wherever it is.
///
/// Exiling from the top of a library until a card matching `until` turns up is that move
/// repeated from the top of the library (702.85a). An `Attempt` announces it; the `Resolve`
/// performs the moves, and the `Did` carries the cards exiled this way in `exiled`, in the
/// order they were exiled (the last matching `until` when there is one).
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct ExileFromTop {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    /// The source of the spell or ability whose resolution exiles the cards.
    #[arg]
    pub source: Entity,
    /// The stack object whose resolution exiles the cards (the source when there is none).
    pub spell: Entity,
    pub zone: terms::Zone,
    /// Exile until a card matching this turns up; that card is exiled too and stops the exile.
    pub until: logic::Filter,
    /// What happens to the exiled cards, applied once they are in exile.
    pub then: Option<Box<logic::Effect>>,
    #[arg]
    pub exiled: Vec<Entity>,
}

impl Event for ExileFromTop {
    const ID: terms::EventId = terms::EventId("701.13a/exile-from-top");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::LIBRARY;
    use crate::THIS;
    use crate::YOU;
    use crate::card_text::creature;
    use crate::logic::event_args::EventArgs;
    use crate::logic::{self, event::Event};
    use crate::terms;

    use bevy::prelude::Entity;

    use super::ExileFromTop;

    #[test]
    fn exile_from_top_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = ExileFromTop {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            spell: Entity::PLACEHOLDER,
            zone: LIBRARY.of(YOU).into(),
            until: creature(),
            then: None,
            exiled: Vec::new(),
        };
        assert_eq!(
            event.arg(ExileFromTop::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(ExileFromTop::ID, terms::EventId("701.13a/exile-from-top"));
        assert_eq!(
            ExileFromTop::HOLDER,
            terms::ArgRef::Arg(ExileFromTop::PLAYER)
        );
        let _ = logic::Filter::from(THIS);
    }
}
