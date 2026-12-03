use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 509.1h, the attacking creature becomes an unblocked creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeUnblocked {
    #[arg]
    pub creature: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for BecomeUnblocked {
    const ID: terms::EventId = terms::EventId("509.1h/become-unblocked");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CREATURE);
}
