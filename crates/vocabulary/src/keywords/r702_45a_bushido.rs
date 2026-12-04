use crate::prelude::*;

/// 702.45a Bushido is a triggered ability. “Bushido N” means “Whenever this creature blocks or
/// becomes blocked, it gets +N/+N until end of turn.” (See rule 509, “Declare Blockers Step.”)
///
/// # Restates
///
/// 702.45b If a creature has multiple instances of bushido, each triggers separately.
#[must_use]
pub fn bushido(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.45/bushido");

fn abilities(keyword: &logic::Keyword) -> Vec<terms::Modification> {
    keyword.params::<terms::KeywordAmount>().map_or_else(Vec::new, |n| {
        vec![
            whenever(THIS.provided(BLOCKS | BECOMES_BLOCKED), |_| {
                THIS.get(pt!(+**n, +**n))
            })
            .into(),
        ]
    })
}
