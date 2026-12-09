use crate::prelude::*;

/// 702.64a Absorb is a static ability. “Absorb N” means “If a source would deal damage to this
/// creature, prevent N of that damage.”
///
/// # Restates
///
/// 702.64b Each absorb ability can prevent only N damage from any one source at any one time. It
/// will apply separately to damage from other sources, or to damage dealt by the same source at a
/// different time.
///
/// 702.64c If an object has multiple instances of absorb, each applies separately.
#[must_use]
pub fn absorb(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.64/absorb");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![
        if_a(any_source())
            .would(DEAL_DAMAGE)
            .by(events::DealDamage::RECIPIENT)
            .to(THIS)
            .prevent(n)
            .modification
    ]
}
