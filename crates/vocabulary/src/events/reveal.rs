use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// 701.20a To reveal a card, show that card to all players for a brief time.
///
/// An `Attempt` announces the reveal of the named `cards` (`events::Reveal`: the cards a
/// search found, 702.29e “reveal it”, 702.53a “reveal that card”); the `Did` carries the
/// same cards, and revealing changes no zone (701.20b). Revealing the top cards of a zone
/// is `events::RevealTop` instead.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Reveal {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cards: Vec<Entity>,
    #[arg]
    pub cause: terms::EventId,
    /// The source of the spell or ability whose resolution reveals the cards.
    #[arg]
    pub source: Entity,
    /// The stack object whose resolution performs the reveal (the source when there is none).
    pub spell: Entity,
}

impl Event for Reveal {
    const ID: terms::EventId = terms::EventId("701.20a/reveal");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Reveal;

    #[test]
    fn reveal_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Reveal {
            player,
            cards: vec![Entity::PLACEHOLDER],
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            spell: Entity::PLACEHOLDER,
        };
        assert_eq!(
            event.arg(Reveal::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Reveal::CARDS),
            Some(logic::ArgValue::Entities(vec![Entity::PLACEHOLDER]))
        );
        assert_eq!(Reveal::ID, terms::EventId("701.20a/reveal"));
        assert_eq!(Reveal::HOLDER, terms::ArgRef::Arg(Reveal::PLAYER));
    }
}
