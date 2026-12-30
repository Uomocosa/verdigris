use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::effects;
use crate::events;
use crate::players;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchCheck {
    pub cause: rules::EventId,
    pub spell: Entity,
    pub count: u32,
    pub filter: effects::Filter,
    pub zone: magic_vocabulary::terms::Zone,
    pub then: Option<Box<magic_vocabulary::logic::Effect>>,
}

#[atomic_delegates]
impl SearchCheck {
    #[must_use]
    pub fn synthetic(
        &self,
        player: players::PlayerId,
        source: Entity,
        found: Vec<Entity>,
    ) -> events::Search {
    }
}
