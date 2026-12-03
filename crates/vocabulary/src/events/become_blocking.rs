use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 509.1g, the creature becomes a blocking creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeBlocking {
    #[arg]
    pub creature: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for BecomeBlocking {
    const ID: terms::EventId = terms::EventId("509.1g/become-blocking");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CREATURE);
}
