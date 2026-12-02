use crate::THIS;
use crate::events;
use crate::logic;
use crate::terms;

/// 702.28a
///
/// Shadow is an evasion ability.
///
/// 702.28b
///
/// A creature with shadow can’t be blocked by creatures without shadow, and a creature without
/// shadow can’t be blocked by creatures with shadow. (See rule 509, “Declare Blockers Step.”)
///
/// 702.28c
///
/// Multiple instances of shadow on the same creature are redundant.
#[must_use]
pub fn r702_28a_r702_28b_r702_28c_shadow() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.28/shadow");
pub const CANT_BE_BLOCKED_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/blockers");
pub const CANT_BLOCK_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/attackers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.as_::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
            .forbid(!events::DeclareBlocker::BLOCKER.has(ID))
            .citing(CANT_BE_BLOCKED_WITHOUT_SHADOW),
        THIS.as_::<events::DeclareBlocker>(events::DeclareBlocker::BLOCKER)
            .forbid(!events::DeclareBlocker::ATTACKER.has(ID))
            .citing(CANT_BLOCK_WITHOUT_SHADOW),
    ]
}
