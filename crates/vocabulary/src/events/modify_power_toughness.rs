use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 613.4c Layer 7c: Effects and counters that modify power and/or toughness (but don’t set power
/// and/or toughness to a specific number or value) are applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct ModifyPowerToughness {
    #[arg]
    pub target: Entity,
    pub power: i32,
    pub toughness: i32,
    pub duration: terms::Duration,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for ModifyPowerToughness {
    const ID: terms::EventId = terms::EventId("613.4c/modify-power-toughness");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TARGET);
}
