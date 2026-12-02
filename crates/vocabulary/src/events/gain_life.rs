use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 119.3 game action of a player gaining life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct GainLife {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
}

impl Event for GainLife {
    const ID: terms::EventId = terms::EventId("119.3/gain-life");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
