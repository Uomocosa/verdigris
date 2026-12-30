use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// 701.12d
///
/// Some spells or abilities may instruct a player to exchange cards in one zone with
/// cards in a different zone (for example, exiled cards and cards in a player’s hand). These
/// spells and abilities work the same as other “exchange” spells and abilities, except they can
/// exchange the cards only if all the cards are owned by the same player, and they can exchange
/// the cards even if one zone is empty.
///
/// 701.12a A spell or ability may instruct players to exchange something (for example, life
/// totals or control of two permanents) as part of its resolution. When such a spell or ability
/// resolves, if the entire exchange can’t be completed, no part of the exchange occurs.
///
/// 701.12e If a card in one zone is exchanged with a card in a different zone, and either of them
/// is attached to an object, that card stops being attached to that object and the other card
/// becomes attached to that object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Exchange {
    #[arg]
    pub object: Entity,
    #[arg]
    pub other: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Exchange {
    const ID: terms::EventId = terms::EventId("701.12d/exchange");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

pub use crate::events::exchange_request::ExchangeRequest;

/// Choice id for choosing the card to exchange with (CR 701.12d).
pub const CHOOSE_EXCHANGE: terms::ChoiceId = terms::ChoiceId("701.12d/exchange");

#[cfg(test)]
mod tests {
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    use super::Exchange;

    #[test]
    fn test_usage() {
        assert_eq!(
            Exchange::args(),
            &[Exchange::OBJECT, Exchange::OTHER, Exchange::CAUSE]
        );
        let exchange = Exchange {
            object: Entity::from_raw_u32(1).unwrap(),
            other: Entity::from_raw_u32(2).unwrap(),
            cause: terms::EventId("702.65a/aura-swap"),
        };
        assert_eq!(exchange.object, Entity::from_raw_u32(1).unwrap());
        assert_eq!(exchange.other, Entity::from_raw_u32(2).unwrap());
    }
}
