use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Cast a card without paying its mana cost (702.88a: "you may cast this card from exile
/// without paying its mana cost").
///
/// An `Attempt` announces the cast; the `Did` says it happened (the card was cast, or the
/// player declined). `card` is the exact object to cast (603.7c: if it is no longer in the
/// zone it is expected to be in, the effect does not affect it); `source` is the ability
/// whose resolution offers the cast.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct CastWithoutPaying {
    #[arg]
    pub card: Entity,
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub source: Entity,
}

impl Event for CastWithoutPaying {
    const ID: terms::EventId = terms::EventId("702.88/cast-without-paying");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::CastWithoutPaying;

    #[test]
    fn cast_without_paying_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = CastWithoutPaying {
            card: Entity::PLACEHOLDER,
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
        };
        assert_eq!(
            event.arg(CastWithoutPaying::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(CastWithoutPaying::CAUSE),
            Some(crate::logic::ArgValue::Event(terms::EventId(
                "608.2/resolve"
            )))
        );
        assert_eq!(
            event.arg(CastWithoutPaying::CARD),
            Some(crate::logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            event.arg(CastWithoutPaying::SOURCE),
            Some(crate::logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            CastWithoutPaying::ID,
            terms::EventId("702.88/cast-without-paying")
        );
        assert_eq!(
            CastWithoutPaying::HOLDER,
            terms::ArgRef::Arg(CastWithoutPaying::PLAYER)
        );
    }
}
