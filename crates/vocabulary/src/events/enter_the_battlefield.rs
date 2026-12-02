use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 110.1 event of a permanent entering the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct EnterTheBattlefield {
    #[arg]
    pub permanent: Entity,
}

impl Event for EnterTheBattlefield {
    const ID: terms::EventId = terms::EventId("110.1/enter-the-battlefield");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
