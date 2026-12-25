use crate::cost;
use crate::prelude::*;

/// 702.41a Affinity is a static ability that functions while the spell with affinity is on the
/// stack. “Affinity for [text]” means “This spell costs {1} less to cast for each [text] you
/// control.”
#[keyword("702.41a/affinity")]
pub fn affinity_for(text: logic::Filter) -> logic::Keyword {
    THIS.costs_less(cost![1] * count(permanent() & text & controlled_by(YOU)))
}
