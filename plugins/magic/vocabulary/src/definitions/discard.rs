use crate::prelude::*;

/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
#[definition("701.9a/discard")]
pub fn discard() -> Definition<events::Discard> {
    events::Discard::happens()
}

/// The cards a discard put into the graveyard (701.9a): “you discarded this card” (702.187b)
/// asks whether this card is among them.
#[must_use]
pub const fn discarded_cards() -> terms::ArgId {
    events::Discard::CARDS
}
