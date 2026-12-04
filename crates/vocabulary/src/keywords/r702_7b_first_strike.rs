use crate::FIRST_COMBAT_DAMAGE_STEP;
use crate::THIS;
use crate::logic;
use crate::modifications;
use crate::terms;

/// 702.7b
///
/// If at least one attacking or blocking creature has first strike or double strike (see rule
/// 702.4) as the combat damage step begins, the only creatures that assign combat damage in that
/// step are those with first strike or double strike. After that step, instead of proceeding to the
/// end of combat step, the phase gets a second combat damage step. The only creatures that assign
/// combat damage in that step are the remaining attackers and blockers that had neither first
/// strike nor double strike as the first combat damage step began, as well as the remaining
/// attackers and blockers that currently have double strike. After that step, the phase proceeds to
/// the end of combat step.
#[must_use]
pub fn first_strike() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.7/first-strike");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    modifications![THIS.join(FIRST_COMBAT_DAMAGE_STEP)]
}
