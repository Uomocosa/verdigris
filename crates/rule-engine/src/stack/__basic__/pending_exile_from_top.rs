use bevy::prelude::Entity;
use vocabulary::logic;

use crate::players;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingExileFromTop {
    pub spell: Entity,
    pub source: Entity,
    pub player: players::PlayerId,
    pub cause: rules::EventId,
    pub exiled: Vec<Entity>,
    pub then: Option<logic::Effect>,
    pub rest: Option<logic::Effect>,
    pub found: Option<Entity>,
}
