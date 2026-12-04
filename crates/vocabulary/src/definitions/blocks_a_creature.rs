use crate::prelude::*;

/// 509.3b
///
/// An ability that reads “Whenever [a creature] blocks a creature, . . .” triggers once for each
/// attacking creature the creature with the ability blocks. It triggers if the creature is declared
/// as a blocker. It will also trigger if an effect causes that creature to block an attacking
/// creature, but only if it wasn’t already blocking that attacking creature at that time. It won’t
/// trigger if the creature is put onto the battlefield blocking.
pub const BLOCKS_A_CREATURE: logic::Definition<events::DeclareBlocker> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("509.3b/blocks-a-creature");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::DeclareBlocker>()
}
