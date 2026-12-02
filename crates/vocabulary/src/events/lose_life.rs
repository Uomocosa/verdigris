use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 119.3 game action of a player losing life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LoseLife {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
}

impl Event for LoseLife {
    const ID: terms::EventId = terms::EventId("119.3/lose-life");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
