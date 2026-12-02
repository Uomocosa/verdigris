use crate::logic::event::Event;
use crate::terms;
use verdigris_event_derive::EventArgs;

/// The CR 121.4 event of a player drawing from an empty library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct DrawFromEmptyLibrary {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for DrawFromEmptyLibrary {
    const ID: terms::EventId = terms::EventId("121.4/draw-from-empty-library");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
