use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 122.6 game action of putting counters on an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct PutCounters {
    #[arg]
    pub recipient: Entity,
    pub kind: terms::CounterId,
    #[arg]
    pub amount: u32,
}

impl Event for PutCounters {
    const ID: terms::EventId = terms::EventId("122.6/put-counters");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::RECIPIENT);
}
