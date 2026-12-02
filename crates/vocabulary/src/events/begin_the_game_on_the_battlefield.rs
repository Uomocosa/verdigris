use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 103.6a event of a card beginning the game on the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BeginTheGameOnTheBattlefield {
    #[arg]
    pub card: Entity,
}

impl Event for BeginTheGameOnTheBattlefield {
    const ID: terms::EventId = terms::EventId("103.6a/begin-the-game-on-the-battlefield");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CARD);
}
