use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 122.3 game action of removing counters from an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct RemoveCounters {
    #[arg]
    pub recipient: Entity,
    #[arg]
    pub kind: terms::CounterId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for RemoveCounters {
    const ID: terms::EventId = terms::EventId("122.3/remove-counters");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::RECIPIENT);
}
