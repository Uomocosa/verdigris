use crate::logic::event::Event;
use crate::terms;
use verdigris_event_derive::EventArgs;

/// 119.5. If an effect sets a player’s life total to a specific number, the player gains or loses
/// the necessary amount of life to end up with the new total.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct SetLifeTotal {
    #[arg]
    pub player: terms::PlayerId,
    pub total: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for SetLifeTotal {
    const ID: terms::EventId = terms::EventId("119.5/set-life-total");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
