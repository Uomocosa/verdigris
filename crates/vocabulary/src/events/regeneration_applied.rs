use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 701.19a event that regeneration is applied to a permanent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct RegenerationApplied {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for RegenerationApplied {
    const ID: terms::EventId = terms::EventId("701.19a/regeneration-applied");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
