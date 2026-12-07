use crate::prelude::*;

/// 702.77a Reinforce is an activated ability that functions only while the card with reinforce is
/// in a player’s hand.
///
/// “Reinforce N—[cost]” means “[Cost], Discard this card: Put N +1/+1 counters on target
/// creature.”
///
/// # Notes
///
/// 702.77b Although the reinforce ability can be activated only if the card is in a player’s hand,
/// it continues to exist while the object is on the battlefield and in all other zones. Therefore
/// objects with reinforce will be affected by effects that depend on objects having one or more
/// activated abilities.
#[must_use]
pub fn reinforce(n: i32, cost: logic::Cost) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, (terms::KeywordAmount(n), cost), |(n, cost)| {
        abilities(*n, *cost)
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.77/reinforce");

fn abilities(n: terms::KeywordAmount, cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost & discard_this(),
            target(1, creature()).get(n * PLUS_ONE_PLUS_ONE)
        )
        .from(HAND)
    ]
}
