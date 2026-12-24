use crate::prelude::*;

/// 702.86a Annihilator is a triggered ability. “Annihilator N” means “Whenever this creature
/// attacks, defending player sacrifices N permanents.”
///
/// # Restates
///
/// 702.86b If a creature has multiple instances of annihilator, each triggers separately.
#[keyword("702.86/annihilator")]
pub fn annihilator(n: i32) -> logic::Keyword {
    whenever(THIS.provided(ATTACK), move |_| {
        DEFENDING_PLAYER.sacrifice(terms::KeywordAmount(n) * permanent())
    })
}
