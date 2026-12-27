use crate::prelude::*;

/// 702.3a
///
/// Defender is a static ability.
#[keyword("702.3/defender", redundant)]
pub fn defender() -> logic::Keyword {
    THIS.cant(attack()).per(CANT_ATTACK)
}

pub const CANT_ATTACK: logic::RestrictionId = logic::RestrictionId::rule("702.3b/defender");
