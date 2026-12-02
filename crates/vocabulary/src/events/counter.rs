use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 701.6a counter game action: a spell is countered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Counter {
    #[arg]
    pub spell: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Counter {
    const ID: terms::EventId = terms::EventId("701.6a/counter");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SPELL);
}
