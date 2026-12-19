use crate::prelude::*;

/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
pub const DISCARD: logic::Definition<events::Discard> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("701.9a/discard");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::Discard>()
}
