use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 701.13a exile game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Exile {
    #[arg]
    pub object: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Exile {
    const ID: terms::EventId = terms::EventId("701.13a/exile");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}
