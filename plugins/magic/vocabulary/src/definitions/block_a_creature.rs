use crate::prelude::*;

/// 509.3b
///
/// An ability that reads “Whenever [a creature] blocks a creature, . . .” triggers once for each
/// attacking creature the creature with the ability blocks. It triggers if the creature is declared
/// as a blocker. It will also trigger if an effect causes that creature to block an attacking
/// creature, but only if it wasn’t already blocking that attacking creature at that time. It won’t
/// trigger if the creature is put onto the battlefield blocking.
#[definition("509.3b/block-a-creature")]
pub fn block_a_creature() -> Definition<events::DeclareBlocker> {
    events::DeclareBlocker::happens()
}
