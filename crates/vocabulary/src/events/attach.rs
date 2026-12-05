use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 701.3a To attach an Aura, Equipment, or Fortification to an object or player means to take it
/// from where it currently is and put it onto that object or player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Attach {
    #[arg]
    pub object: Entity,
    #[arg]
    pub target: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Attach {
    const ID: terms::EventId = terms::EventId("701.3/attach");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}
