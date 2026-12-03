use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 603.6c zone change: a permanent moves from the battlefield to another zone, becoming
/// `new_object` there (400.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LeaveTheBattlefield {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub new_object: Entity,
}

impl Event for LeaveTheBattlefield {
    const ID: terms::EventId = terms::EventId("603.6c/leave-the-battlefield");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
