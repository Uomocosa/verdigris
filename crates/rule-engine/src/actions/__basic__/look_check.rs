use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookCheck {
    pub cause: rules::EventId,
    pub spell: Entity,
    pub count: u32,
    pub zone: terms::Zone,
    pub then: Option<Box<magic_vocabulary::logic::Effect>>,
    pub pair: Option<terms::LinkPair>,
    pub looked: Vec<Entity>,
}
