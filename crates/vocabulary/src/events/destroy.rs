use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 701.8a destroy game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Destroy {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Destroy {
    const ID: terms::EventId = terms::EventId("701.8a/destroy");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
