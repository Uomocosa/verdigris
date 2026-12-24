use crate::prelude::*;

/// 702.68a Frenzy is a triggered ability. “Frenzy N” means “Whenever this creature attacks and
/// isn’t blocked, it gets +N/+0 until end of turn.”
///
/// # Restates
///
/// 702.68b If a creature has multiple instances of frenzy, each triggers separately.
#[keyword("702.68/frenzy")]
pub fn frenzy(n: i32) -> logic::Keyword {
    whenever(THIS.provided(ATTACKING & ISNT_BLOCKED), move |_| {
        THIS.get(pt!(+n, +0)).until_end_of_turn()
    })
}
