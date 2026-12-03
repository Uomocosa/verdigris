use crate::logic;
use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 613.1f Layer 6: Ability-adding effects, keyword counters, ability-removing effects, and effects
/// that say an object can’t have an ability are applied.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct GainKeyword {
    #[arg]
    pub target: Entity,
    pub keyword: logic::Keyword,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for GainKeyword {
    const ID: terms::EventId = terms::EventId("613.1f/gain-keyword");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TARGET);
}
