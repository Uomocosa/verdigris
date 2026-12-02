use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 104.2 event of a player winning the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct WinGame {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for WinGame {
    const ID: terms::EventId = terms::EventId("104.2/win-game");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
