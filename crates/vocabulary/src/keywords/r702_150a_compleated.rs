use crate::prelude::*;

/// 702.150a
///
/// Compleated is a static ability found on some planeswalker cards. Compleated means
/// “If this permanent would enter with one or more loyalty counters on it and the
/// player who cast it chose to pay life for any part of its cost represented by
/// Phyrexian mana symbols, it instead enters the battlefield with that many loyalty
/// counters minus two for each of those mana symbols.”
///
/// # Notes
///
/// The replacement is the general “instead enters with that many counters”
/// (`instead_enters_with`), with the count `entering_counters(LOYALTY)` minus two
/// for each `phyrexian_life_paid()`: the number of Phyrexian mana symbols paid
/// with life, recorded on the spell when its cost was paid
/// (`stack::PhyrexianLifePaid` in the rule engine) and read back like
/// `stack::ChosenX` and `stack::ColorsOfManaSpent`, as 400.7d allows: “An ability
/// of a permanent can reference information about the spell that became that
/// permanent as it resolved, including what costs were paid to cast that spell or
/// what mana was spent to pay those costs.” A permanent put onto the battlefield
/// without being cast has no such record, so nothing is taken off. The Scryfall
/// ruling of 2022-02-18 agrees: “Compleated is a replacement effect, and it
/// applies only to a permanent that is entering the battlefield with loyalty
/// counters. Any other replacement effect that would apply to the number of
/// loyalty counters it enters the battlefield with will apply as normal.”
///
/// Order: the 614 pipeline takes an “instead enters with counters” replacement
/// after every other entering replacement, so it reads the loyalty counters
/// already on the entering move (306.5b's intrinsic enters-with is an earlier
/// replacement on the same card) and takes two off for each symbol paid with
/// life; a loyalty-adding replacement coming after compleated in timestamp
/// order keeps its full amount, where rule 616.1 would let the affected player
/// choose the order. Loyalty abilities (306.5d/606) are not modelled yet, so
/// fixtures with this keyword write no loyalty abilities.
#[must_use]
pub fn compleated() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.150/compleated");

fn abilities() -> Vec<terms::Modification> {
    modifications![instead_enters_with(
        (entering_counters(LOYALTY) - terms::KeywordAmount(2) * phyrexian_life_paid()) * LOYALTY
    )]
}
