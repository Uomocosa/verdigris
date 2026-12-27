use crate::prelude::*;

/// 702.69a
///
/// Gravestorm is a triggered ability that functions on the stack. “Gravestorm” means
/// “When you cast this spell, copy it for each permanent that was put into a graveyard from
/// the battlefield this turn. If the spell has any targets, you may choose new targets for
/// any of the copies.”
///
/// # See also
///
/// 702.69b If a spell has multiple instances of gravestorm, each triggers separately.
#[keyword("702.69a/gravestorm")]
pub fn gravestorm() -> logic::Keyword {
    when(THIS.provided(CAST), |_| {
        copy(THIS) * happened(permanent().provided(DIE)).within(THIS_TURN).count().into()
    })
}
