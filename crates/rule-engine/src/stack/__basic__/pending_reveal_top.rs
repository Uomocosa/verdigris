use bevy::prelude::Entity;
use vocabulary::logic;

use crate::players;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRevealTop {
    pub spell: Entity,
    pub source: Entity,
    pub player: players::PlayerId,
    pub cause: rules::EventId,
    pub zone: vocabulary::terms::OwnedZoneName,
    pub revealed: Vec<Entity>,
    pub then: Option<logic::Effect>,
    pub rest: Option<logic::Effect>,
    pub outstanding: u32,
}
