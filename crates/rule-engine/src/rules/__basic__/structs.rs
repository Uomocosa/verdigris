use bevy::prelude::Entity;

use crate::abilities;
use crate::actions;
use crate::events;
use crate::rules;

pub struct SpecialActionMove {
    pub cost: magic_vocabulary::logic::Mana,
    pub movement: events::MoveToZone,
}

pub struct SpecialActionRestrictions {
    pub not_own_turn: Option<magic_vocabulary::logic::RestrictionId>,
    pub not_main_phase: Option<magic_vocabulary::logic::RestrictionId>,
    pub stack_not_empty: Option<magic_vocabulary::logic::RestrictionId>,
    pub not_in_hand: Option<magic_vocabulary::logic::RestrictionId>,
    pub not_owned: Option<magic_vocabulary::logic::RestrictionId>,
    pub no_ability: magic_vocabulary::logic::RestrictionId,
    pub cannot_pay: magic_vocabulary::logic::RestrictionId,
    pub designation: Option<(
        magic_vocabulary::terms::Designation,
        magic_vocabulary::logic::RestrictionId,
    )>,
    pub cannot_begin_casting: Option<magic_vocabulary::logic::RestrictionId>,
}

pub struct PendingEntering<E> {
    pub choice: actions::Choice,
    pub event: E,
    pub applied: Vec<rules::ReplacementInstance>,
    pub instance: rules::ReplacementInstance,
    pub modification: magic_vocabulary::terms::EnteringModification,
}

pub struct FunctioningStaticChange {
    pub source: Entity,
    pub timestamp: u64,
    pub ability: abilities::Continuous,
}

pub struct ComponentTableEntry {
    pub id: magic_vocabulary::terms::ComponentId,
    pub has: rules::HasComponent,
    pub targets: Option<rules::ComponentTargets>,
}
