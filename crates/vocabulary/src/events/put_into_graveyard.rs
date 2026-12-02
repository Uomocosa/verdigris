use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 404.1 game action of putting an object into a graveyard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct PutIntoGraveyard {
    #[arg]
    pub object: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for PutIntoGraveyard {
    const ID: terms::EventId = terms::EventId("404.1/put-into-graveyard");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}
