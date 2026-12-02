use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 701.26a tap game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Tap {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Tap {
    const ID: terms::EventId = terms::EventId("701.26a/tap");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
