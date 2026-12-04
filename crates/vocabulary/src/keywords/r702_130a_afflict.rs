use crate::prelude::*;

/// 702.130a Afflict is a triggered ability. “Afflict N” means “Whenever this creature becomes
/// blocked, defending player loses N life.”
///
/// # Restates
///
/// 702.130b If a creature has multiple instances of afflict, each triggers separately.
#[must_use]
pub fn afflict(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.130/afflict");

fn abilities(keyword: &logic::Keyword) -> Vec<terms::Modification> {
    keyword.params::<terms::KeywordAmount>().map_or_else(Vec::new, |n| {
        vec![
            whenever(
                THIS.provided(BECOMES_BLOCKED),
                DEFENDING_PLAYER
                    .lose_life(terms::Amount::Fixed(u32::try_from(**n).unwrap_or_default())),
            )
            .into(),
        ]
    })
}
