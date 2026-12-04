use crate::prelude::*;

/// 509.3a
///
/// An ability that reads “Whenever [a creature] blocks, . . .” generally triggers only once each
/// combat for that creature, even if it blocks multiple creatures. It triggers if the creature is
/// declared as a blocker. It will also trigger if that creature becomes a blocker as the result of
/// an effect, but only if it wasn’t a blocking creature at that time. (See rule 509.1g.) It won’t
/// trigger if the creature is put onto the battlefield blocking.
pub const BLOCKS: logic::Definition<events::BecomeBlocking> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("509.3a/blocks");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::BecomeBlocking>()
}
