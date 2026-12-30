use crate::prelude::*;

/// 702.38a
///
/// Amplify is a static ability. “Amplify N” means “As this object enters, reveal any
/// number of cards from your hand that share a creature type with it. This permanent enters with
/// N +1/+1 counters on it for each card revealed this way. You can’t reveal this card or any
/// other cards that are entering the battlefield at the same time as this card.”
///
/// 702.38b If a creature has multiple instances of amplify, each one works separately.
///
/// # Notes
///
/// 614.12a: the reveal choice is made before the permanent enters (`r614_1a_r614_5_r616_1`);
/// candidates are cards in the controller's hand sharing a creature type with the entering
/// object, so this card (entering from the stack, not in hand) cannot be revealed. Cards
/// entering at the same time are not in hand either, so the simultaneous-entry case needs no
/// extra exclusion today. 702.38b: a second instance on one permanent applies separately
/// (`replacements` lets a source apply a change once per matching instance). Riot (702.136b) is not
/// marked yet. Revealing changes no game state today (no revealed marker). The filter written
/// below is the one the engine reads: the reveal is a `Matching` pick carrying that filter,
/// with the entering object as its context (`r614_1a_r614_5_r616_1`), so
/// `sharing_a(CREATURE_TYPE).with(THIS)` is solved against the entering object.
#[keyword("702.38/amplify")]
pub fn amplify(n: i32) -> logic::Keyword {
    let reveal_from_hand =
        any_number_of(card() & in_zone(HAND.of(YOU)) & sharing_a(CREATURE_TYPE).with(THIS));
    as_enters(reveal(reveal_from_hand))
        .then(|revealed| enters_with(n * revealed.count() * PLUS_ONE_PLUS_ONE))
}
