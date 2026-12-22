use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Choice id for choosing which of the looked-at cards to exile (702.75a).
pub const HIDEAWAY_CHOOSE: terms::ChoiceId = terms::ChoiceId("702.75a/hideaway");

/// The CR 702.75 hideaway action. An `Attempt` announces the hideaway; the `Did` says it
/// happened. `source` is the permanent with hideaway and `amount` is its N.
///
/// 702.75a Hideaway is a triggered ability. “Hideaway N” means “When this permanent enters,
/// look at the top N cards of your library. Exile one of them face down and put the rest on the
/// bottom of your library in a random order. The exiled card gains ‘The player who controls the
/// permanent that exiled this card may look at this card in the exile zone.’”
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Hideaway {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub source: Entity,
    #[arg]
    pub amount: u32,
}

impl Event for Hideaway {
    const ID: terms::EventId = terms::EventId("702.75/hideaway");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Hideaway;

    #[test]
    fn hideaway_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Hideaway {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            amount: 4,
        };
        assert_eq!(
            event.arg(Hideaway::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Hideaway::CAUSE),
            Some(crate::logic::ArgValue::Event(terms::EventId(
                "608.2/resolve"
            )))
        );
        assert_eq!(
            event.arg(Hideaway::SOURCE),
            Some(crate::logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            event.arg(Hideaway::AMOUNT),
            Some(crate::logic::ArgValue::Amount(4))
        );
        assert_eq!(Hideaway::ID, terms::EventId("702.75/hideaway"));
        assert_eq!(Hideaway::HOLDER, terms::ArgRef::Arg(Hideaway::PLAYER));
    }
}
