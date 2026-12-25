use crate::prelude::*;

/// 702.104a
///
/// Tribute is a static ability that functions as the creature with tribute is entering the
/// battlefield. “Tribute N” means “As this creature enters, choose an opponent. That player
/// may put an additional N +1/+1 counters on it as it enters.”
///
/// 702.104b Objects with tribute have triggered abilities that check “if tribute wasn’t paid.”
/// This condition is true if the opponent chosen as a result of the tribute ability didn’t have
/// the creature enter the battlefield with +1/+1 counters as specified by the creature’s tribute
/// ability.
///
/// # Notes
///
/// 614.12a: the opponent is chosen, and that player decides, before the creature enters
/// (`r614_1a_r614_5_r616_1`), through the same `as_enters` choice as devour and read ahead:
/// the counters are the follow-up's, read from what was chosen (1 if that player put them on
/// it, 0 if they declined). 702.104b's "tribute wasn't paid" condition is tracked with the
/// internal `TRIBUTE_PAID` designation, which the follow-up writes on the new object when the
/// chosen opponent puts the counters on it; the CR defines no designation for it, so cards
/// write `!THIS.is(TRIBUTE_PAID)`. Multiple instances of tribute on one permanent are not
/// distinguished yet, as with riot (702.136b).
pub const TRIBUTE_PAID: terms::Designation = terms::Designation("702.104/tribute-paid");

#[must_use]
pub fn tribute(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |amount| abilities(*amount))
}

const ID: terms::KeywordId = terms::KeywordId("702.104/tribute");

fn abilities(amount: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![as_enters(YOU.choose_opponent()).then(move |chosen| {
        enters_with(amount * chosen.count() * PLUS_ONE_PLUS_ONE)
            .with_follow_up(THIS.becomes(TRIBUTE_PAID))
    })]
}
