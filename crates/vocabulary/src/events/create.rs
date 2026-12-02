use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 111.1 game action of creating a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Create {
    #[arg]
    pub token: Entity,
}

impl Event for Create {
    const ID: terms::EventId = terms::EventId("111.1/create");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TOKEN);
}
