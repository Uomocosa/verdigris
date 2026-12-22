use bevy::prelude::Entity;

use crate::players;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingHideaway {
    pub player: players::PlayerId,
    pub cause: rules::EventId,
    pub source: Entity,
    pub cards: Vec<Entity>,
}
