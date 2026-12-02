use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 509.1a game action of declaring blockers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareBlockers {
    #[arg]
    pub blockers: Vec<Entity>,
}

impl Event for DeclareBlockers {
    const ID: terms::EventId = terms::EventId("509.1a/declare-blockers");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::BLOCKERS);
}
