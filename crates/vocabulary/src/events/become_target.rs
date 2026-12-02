use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 601.2c game action of becoming the target of a spell or ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeTarget {
    #[arg]
    pub target: Entity,
    #[arg]
    pub spell_or_ability: Entity,
}

impl Event for BecomeTarget {
    const ID: terms::EventId = terms::EventId("601.2c/become-target");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TARGET);
}
