use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Entity, Query};
use magic_vocabulary::logic;

use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingTopCard {
    pub spell: Entity,
    pub source: Entity,
    pub player: players::PlayerId,
    pub cause: rules::EventId,
    pub kind: stack::PendingTopKind,
    pub zone: magic_vocabulary::terms::Zone,
    pub cards: Vec<Entity>,
    pub then: Option<logic::Effect>,
    pub rest: Option<logic::Effect>,
    pub outstanding: u32,
    pub found: Option<Entity>,
}

#[atomic_delegates]
impl PendingTopCard {
    pub fn not_cast(
        &self,
        lookup: &zones::ZoneLookup,
        in_zones: &Query<&zones::InZone>,
        left: &zones::LeftZoneLookup,
    ) -> Vec<Entity> {
    }
}
