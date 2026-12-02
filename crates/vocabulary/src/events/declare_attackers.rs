use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 508.1a game action of declaring attackers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareAttackers {
    #[arg]
    pub attackers: Vec<Entity>,
}

impl Event for DeclareAttackers {
    const ID: terms::EventId = terms::EventId("508.1a/declare-attackers");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::ATTACKERS);
}
