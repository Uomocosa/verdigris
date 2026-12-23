use crate::logic;
use crate::terms;
use bevy::prelude::{Entity, Message};

/// A request for a player to sacrifice a permanent.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct SacrificeRequest {
    pub player: terms::PlayerId,
    pub count: u32,
    pub cause: terms::EventId,
    /// The source of the spell or ability asking for the sacrifice (702.110b). (CR 113.7)
    pub source: Entity,
    pub filter: logic::Filter,
}
