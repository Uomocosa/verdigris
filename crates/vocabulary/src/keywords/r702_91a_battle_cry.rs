use crate::prelude::*;

/// 702.91a Battle cry is a triggered ability. “Battle cry” means “Whenever this creature attacks,
/// each other attacking creature gets +1/+0 until end of turn.”
///
/// # Restates
///
/// 702.91b If a creature has multiple instances of battle cry, each triggers separately.
#[must_use]
pub fn battle_cry() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.91/battle-cry");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        whenever(THIS.provided(ATTACKS), |_| {
            each(another_creature() & attacking()).get(pt!(+1, +0))
        })
        .into(),
    ]
}
