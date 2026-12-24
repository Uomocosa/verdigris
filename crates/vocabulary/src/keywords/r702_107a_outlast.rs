use crate::prelude::*;

/// 702.107a Outlast is an activated ability. “Outlast [cost]” means “[Cost], {T}: Put a +1/+1
/// counter on this creature. Activate only as a sorcery.”
#[must_use]
pub fn outlast(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.107/outlast");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost & tap_this(),
            put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS)
        )
        .only_as_a_sorcery()
    ]
}
