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
#[must_use]
pub fn storm() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.40a/storm");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(CAST), |_| copy(THIS)
        * happened(cast_by(PLAYER)).count().before(THIS).this_turn())]
}
