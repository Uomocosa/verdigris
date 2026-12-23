use crate::cost;
use crate::prelude::*;

/// 702.41a Affinity is a static ability that functions while the spell with affinity is on the
/// stack. “Affinity for [text]” means “This spell costs {1} less to cast for each [text] you
/// control.”
#[must_use]
pub fn affinity_for(text: logic::Filter) -> logic::Keyword {
    logic::Keyword::from_params(ID, text, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.41a/affinity");

fn abilities(text: &logic::Filter) -> Vec<terms::Modification> {
    modifications![
        THIS.costs_less(cost![1] * count(permanent() & text.clone() & controlled_by(YOU)))
    ]
}
