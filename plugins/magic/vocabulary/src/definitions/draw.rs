use crate::prelude::*;

/// 121.1.
///
/// A player draws a card by putting the top card of their library into their hand. This is done
/// as a turn-based action during each player’s draw step. It may also be done as part of a cost or
/// effect of a spell or ability.
#[definition("121.1/draw")]
pub fn draw() -> Definition<events::Draw> {
    events::Draw::happens()
}

#[must_use]
pub const fn drawn() -> terms::ArgId {
    events::Draw::DRAWN
}

/// The player drawing a card (121.1).
#[must_use]
pub const fn drawer() -> terms::ArgId {
    events::Draw::PLAYER
}
