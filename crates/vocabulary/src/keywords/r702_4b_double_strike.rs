use crate::THIS;
use crate::logic;
use crate::modifications;
use crate::terms;
use crate::{FIRST_STRIKE_DAMAGE_STEP, REGULAR_DAMAGE_STEP};

/// 702.4b
///
/// If at least one attacking or blocking creature has first strike (see rule 702.7) or double
/// strike as the combat damage step begins, the only creatures that assign combat damage in that
/// step are those with first strike or double strike. After that step, instead of proceeding to the
/// end of combat step, the phase gets a second combat damage step. The only creatures that assign
/// combat damage in that step are the remaining attackers and blockers that had neither first
/// strike nor double strike as the first combat damage step began, as well as the remaining
/// attackers and blockers that currently have double strike. After that step, the phase proceeds to
/// the end of combat step.
#[must_use]
pub fn double_strike() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.4/double-strike");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.join(FIRST_STRIKE_DAMAGE_STEP),
        THIS.join(REGULAR_DAMAGE_STEP),
    ]
}
