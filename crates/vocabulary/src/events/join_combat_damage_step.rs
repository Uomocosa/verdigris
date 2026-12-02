use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 510.4 event of a creature joining the combat damage step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct JoinCombatDamageStep {
    #[arg]
    pub creature: Entity,
}

impl Event for JoinCombatDamageStep {
    const ID: terms::EventId = terms::EventId("510.4/join-combat-damage-step");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CREATURE);
}
