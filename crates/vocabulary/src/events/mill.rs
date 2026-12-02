use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 701.17a mill game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Mill {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Mill {
    const ID: terms::EventId = terms::EventId("701.17a/mill");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
