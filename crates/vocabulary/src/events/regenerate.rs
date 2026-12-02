use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 701.19a regenerate game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Regenerate {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Regenerate {
    const ID: terms::EventId = terms::EventId("701.19a/regenerate");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
