use crate::prelude::*;

/// 702.86a Annihilator is a triggered ability. “Annihilator N” means “Whenever this creature
/// attacks, defending player sacrifices N permanents.”
///
/// # Restates
///
/// 702.86b If a creature has multiple instances of annihilator, each triggers separately.
#[must_use]
pub fn annihilator(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n)).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.86/annihilator");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(ATTACK), |_| {
        DEFENDING_PLAYER.sacrifice(n, permanent())
    })]
}
