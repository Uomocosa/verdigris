use crate::prelude::*;

/// 702.107a Outlast is an activated ability. “Outlast [cost]” means “[Cost], {T}: Put a +1/+1
/// counter on this creature. Activate only as a sorcery.”
#[keyword("702.107/outlast")]
pub fn outlast(cost: logic::Mana) -> logic::Keyword {
    activated(
        cost & tap(THIS),
        put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS),
    )
    .only_as_a_sorcery()
}
