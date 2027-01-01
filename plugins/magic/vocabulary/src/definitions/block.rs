use crate::prelude::*;

/// 509.3a
///
/// An ability that reads “Whenever [a creature] blocks, . . .” generally triggers only once each
/// combat for that creature, even if it blocks multiple creatures. It triggers if the creature is
/// declared as a blocker. It will also trigger if that creature becomes a blocker as the result of
/// an effect, but only if it wasn’t a blocking creature at that time. (See rule 509.1g.) It won’t
/// trigger if the creature is put onto the battlefield blocking.
#[definition("509.3a/block")]
pub fn block() -> Definition<events::BecomeBlocking> {
    events::BecomeBlocking::happens()
}
