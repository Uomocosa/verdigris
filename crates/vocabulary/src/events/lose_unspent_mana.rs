use crate::logic::event::Event;
use crate::terms;
use verdigris_event_derive::EventArgs;

/// The CR 106.4 event of a player losing unspent mana.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LoseUnspentMana {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for LoseUnspentMana {
    const ID: terms::EventId = terms::EventId("106.4/lose-unspent-mana");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}
