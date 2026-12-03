use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 121.1 draw game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Draw {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Draw {
    const ID: terms::EventId = terms::EventId("121.1/draw");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);

    #[rustfmt::skip]
    fn individual_events(&self) -> Vec<Self> {
        (0..self.amount).map(|_| Self { amount: 1, ..*self }).collect()
    }
}
