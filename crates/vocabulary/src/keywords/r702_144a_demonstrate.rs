use crate::prelude::*;

/// 702.144a
///
/// Demonstrate is a triggered ability. “Demonstrate” means “When you cast this
/// spell, you may copy it and you may choose new targets for the copy. If you copy the spell,
/// choose an opponent. That player copies the spell and may choose new targets for that
/// copy.”
#[keyword("702.144a/demonstrate")]
pub fn demonstrate() -> logic::Keyword {
    whenever(THIS.provided(CAST), |_| {
        YOU.may(copy(THIS) & choose(1, an(OPPONENT)).then(|chosen| chosen.object().copy(THIS)))
    })
}
