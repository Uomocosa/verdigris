use bevy::prelude::Entity;
use vocabulary::terms;

use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookCheck {
    pub cause: rules::EventId,
    pub spell: Entity,
    pub count: u32,
    pub zone: terms::OwnedZoneName,
    pub then: Option<Box<vocabulary::logic::Effect>>,
    pub pair: Option<terms::LinkPair>,
    pub looked: Vec<Entity>,
}
