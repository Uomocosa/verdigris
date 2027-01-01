use crate::prelude::*;

/// 119.9.
///
/// Some triggered abilities are written, “Whenever [a player] gains life, . . . .” Such abilities
/// are treated as though they are written, “Whenever a source causes [a player] to gain life, . . .
/// .” If a player gains 0 life, no life gain event has occurred, and these abilities won’t trigger.
#[definition("119.9/gain-life")]
pub fn gain_life() -> Definition<events::GainLife> {
    events::GainLife::happens()
}
