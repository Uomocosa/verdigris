use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// A player adding an extra phase to the turn (CR 500.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AddPhase {
    #[arg]
    pub player: terms::PlayerId,
    pub phase: logic::Phase,
}

impl Event for AddPhase {
    const ID: terms::EventId = terms::EventId("500.8/add-phase");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
