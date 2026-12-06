use crate::prelude::*;

/// 121.4.
///
/// A player who attempts to draw a card from a library with no cards in it loses the game the
/// next time a player would receive priority. (This is a state-based action. See rule 704.)
pub const DRAW_FROM_EMPTY_LIBRARY: logic::Definition<events::DrawFromEmptyLibrary> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("121.4/draws-from-empty-library");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::DrawFromEmptyLibrary>()
}
