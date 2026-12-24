use crate::prelude::*;

/// 702.118b
///
/// A creature with skulk can’t be blocked by creatures with greater power. (See rule 509,
/// “Declare Blockers Step.”)
///
/// # Restates
///
/// 702.118a Skulk is an evasion ability.
///
/// 702.118c Multiple instances of skulk on the same creature are redundant.
///
/// # See also
///
/// 509.1b The defending player checks each creature they control to see whether it’s affected by
/// any restrictions (effects that say a creature can’t block, or that it can’t block unless some
/// condition is met). If any restrictions are being disobeyed, the declaration of blockers is
/// illegal.
#[must_use]
pub fn skulk() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.118/skulk");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.118b/blockers");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked())
            .by(creature() & power().is(greater_than(power().of(THIS))))
            .per(BLOCKERS),
    ]
}
