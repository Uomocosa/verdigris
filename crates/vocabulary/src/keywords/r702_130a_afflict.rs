use crate::prelude::*;

/// 702.130a Afflict is a triggered ability. “Afflict N” means “Whenever this creature becomes
/// blocked, defending player loses N life.”
///
/// # Restates
///
/// 702.130b If a creature has multiple instances of afflict, each triggers separately.
#[must_use]
pub fn afflict(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.130/afflict");

fn abilities(keyword: &logic::Keyword) -> Vec<terms::Modification> {
    keyword.params::<terms::KeywordAmount>().map_or_else(Vec::new, |n| {
        vec![
            whenever(THIS.provided(BECOMES_BLOCKED), |_| {
                DEFENDING_PLAYER.lose_life(*n)
            })
            .into(),
        ]
    })
}
