use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 104.3 event of a player losing the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LoseGame {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for LoseGame {
    const ID: terms::EventId = terms::EventId("104.3/lose-game");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
