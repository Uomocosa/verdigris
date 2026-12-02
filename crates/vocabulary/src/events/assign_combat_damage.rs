use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the damage source is not a blocking creature (CR 510.1c).
pub const NOT_A_BLOCKER: logic::RestrictionId = logic::RestrictionId::rule("510.1c/not-a-blocker");

/// The CR 510.1c combat damage assignment game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AssignCombatDamage {
    #[arg]
    pub target: Entity,
    #[arg]
    pub source: Entity,
    #[arg]
    pub amount: u32,
}

impl Event for AssignCombatDamage {
    const ID: terms::EventId = terms::EventId("510.1c/assign-combat-damage");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SOURCE);
}
