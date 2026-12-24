use crate::prelude::*;

/// 702.130a Afflict is a triggered ability. “Afflict N” means “Whenever this creature becomes
/// blocked, defending player loses N life.”
///
/// # Restates
///
/// 702.130b If a creature has multiple instances of afflict, each triggers separately.
#[keyword("702.130/afflict")]
pub fn afflict(n: i32) -> logic::Keyword {
    whenever(THIS.provided(BECOME_BLOCKED), move |_| {
        DEFENDING_PLAYER.lose_life(n)
    })
}
