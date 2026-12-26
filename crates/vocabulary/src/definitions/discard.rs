use crate::prelude::*;

/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
pub const DISCARD: logic::Definition<events::Discard> = logic::Definition::new(ID, default);

/// The cards a discard put into the graveyard (701.9a): “you discarded this card” (702.187b)
/// asks whether this card is among them.
#[must_use]
pub const fn discarded_cards() -> terms::ArgId {
    events::Discard::CARDS
}

const ID: terms::DefinitionId = terms::DefinitionId("701.9a/discard");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::Discard>()
}
