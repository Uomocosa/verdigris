use crate::prelude::*;

/// 702.70a Poisonous is a triggered ability.
///
/// “Poisonous N” means “Whenever this creature deals combat damage to a player, that player gets N
/// poison counters.” (For information about poison counters, see rule 104.3d.)
///
/// # Restates
///
/// 702.70b If a creature has multiple instances of poisonous, each triggers separately.
///
/// # See also
///
/// 122.1f If a player has ten or more poison counters, that player loses the game as a state-based
/// action. See rule 704. A player is “poisoned” if they have one or more poison counters. (See
/// rule 810 for additional rules for Two-Headed Giant games.)
#[must_use]
pub fn poisonous(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.70/poisonous");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(DEALS_COMBAT_DAMAGE & player().of(recipient())),
        move |dealt| (n * POISON).on(dealt.recipient()),
    )]
}
