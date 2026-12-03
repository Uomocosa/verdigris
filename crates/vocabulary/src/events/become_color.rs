use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 613.1e Layer 5: Color-changing effects are applied.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeColor {
    #[arg]
    pub target: Entity,
    pub colors: Vec<terms::Color>,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for BecomeColor {
    const ID: terms::EventId = terms::EventId("613.1e/become-color");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TARGET);
}
