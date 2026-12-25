use crate::prelude::*;

/// 702.45a Bushido is a triggered ability. “Bushido N” means “Whenever this creature blocks or
/// becomes blocked, it gets +N/+N until end of turn.” (See rule 509, “Declare Blockers Step.”)
///
/// # Restates
///
/// 702.45b If a creature has multiple instances of bushido, each triggers separately.
#[keyword("702.45/bushido")]
pub fn bushido(n: i32) -> logic::Keyword {
    whenever(THIS.provided(BLOCK | BECOME_BLOCKED), move |_| {
        THIS.get(pt!(+n, +n)).until_end_of_turn()
    })
}
