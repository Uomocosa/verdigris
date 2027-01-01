use crate::prelude::*;

/// 121.4.
///
/// A player who attempts to draw a card from a library with no cards in it loses the game the
/// next time a player would receive priority. (This is a state-based action. See rule 704.)
#[definition("121.4/draw-from-empty-library")]
pub fn draw_from_empty_library() -> Definition<events::DrawFromEmptyLibrary> {
    events::DrawFromEmptyLibrary::happens()
}
