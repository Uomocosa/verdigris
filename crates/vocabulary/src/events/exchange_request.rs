use crate::logic;
use crate::terms;
use bevy::prelude::{Entity, Message};

/// A request for a player to choose the card exchanged with `object` (CR 701.12d).
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct ExchangeRequest {
    pub object: Entity,
    pub player: terms::PlayerId,
    /// The object that generated the spell or ability asking for the exchange.
    pub source: Entity,
    pub filter: logic::Filter,
    pub cause: terms::EventId,
}
