use crate::prelude::*;

/// 702.68a Frenzy is a triggered ability. “Frenzy N” means “Whenever this creature attacks and
/// isn’t blocked, it gets +N/+0 until end of turn.”
///
/// # Restates
///
/// 702.68b If a creature has multiple instances of frenzy, each triggers separately.
#[must_use]
pub fn frenzy(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n)).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.68/frenzy");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(ATTACKING & ISNT_BLOCKED),
        move |_| { THIS.get(pt!(+*n, +0)).until_end_of_turn() }
    )]
}
