use crate::logic;
use crate::terms;
use bevy::prelude::Message;

/// A request for a player to sacrifice a permanent.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct SacrificeRequest {
    pub player: terms::PlayerId,
    pub count: u32,
    pub cause: terms::EventId,
    pub filter: logic::Filter,
}
