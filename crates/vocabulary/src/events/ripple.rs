use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Choice id for choosing which revealed cards to cast (702.60a).
pub const RIPPLE_CAST: terms::ChoiceId = terms::ChoiceId("702.60/ripple-cast");

/// The CR 702.60 ripple action. An `Attempt` announces the ripple; the `Did` says it
/// happened. `source` is the spell with ripple and `amount` is its N.
///
/// 702.60a Ripple is a triggered ability that functions only while the card with ripple is on
/// the stack. “Ripple N” means “When you cast this spell, you may reveal the top N cards of
/// your library, or, if there are fewer than N cards in your library, you may reveal all the
/// cards in your library. If you reveal cards from your library this way, you may cast any of
/// those cards with the same name as this spell without paying their mana costs, then put all
/// revealed cards not cast this way on the bottom of your library in any order.”
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Ripple {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub source: Entity,
    #[arg]
    pub amount: u32,
}

impl Event for Ripple {
    const ID: terms::EventId = terms::EventId("702.60/ripple");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::{RIPPLE_CAST, Ripple};

    #[test]
    fn ripple_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Ripple {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            amount: 4,
        };
        assert_eq!(
            event.arg(Ripple::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Ripple::AMOUNT),
            Some(crate::logic::ArgValue::Amount(4))
        );
        assert_eq!(Ripple::ID, terms::EventId("702.60/ripple"));
        assert_eq!(Ripple::HOLDER, terms::ArgRef::Arg(Ripple::PLAYER));
        assert_eq!(RIPPLE_CAST, terms::ChoiceId("702.60/ripple-cast"));
    }
}
