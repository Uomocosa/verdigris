use crate::prelude::*;

/// 119.9.
///
/// Some triggered abilities are written, “Whenever [a player] gains life, . . . .” Such abilities
/// are treated as though they are written, “Whenever a source causes [a player] to gain life, . . .
/// .” If a player gains 0 life, no life gain event has occurred, and these abilities won’t trigger.
pub const GAINS_LIFE: logic::Definition<events::GainLife> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("119.9/gains-life");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::GainLife>()
}
