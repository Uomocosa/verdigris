use crate::prelude::*;

/// 702.40a
///
/// Storm is a triggered ability that functions on the stack. “Storm” means “When you
/// cast this spell, copy it for each other spell that was cast before it this turn. If the
/// spell has any targets, you may choose new targets for any of the copies.”
///
/// # See also
///
/// 702.40b If a spell has multiple instances of storm, each triggers separately.
#[keyword("702.40a/storm")]
pub fn storm() -> logic::Keyword {
    when(THIS.provided(CAST), |_| {
        copy(THIS) * happened(PLAYER.cast(spell())).within(THIS_TURN).before(THIS).count().into()
    })
}
