use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// A player adding an extra turn, with the event that caused it (CR 500.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AddTurn {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for AddTurn {
    const ID: terms::EventId = terms::EventId("500.7/add-turn");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
