use crate::prelude::*;

/// 702.60a
///
/// Ripple is a triggered ability that functions only while the card with ripple is on the
/// stack. “Ripple N” means “When you cast this spell, you may reveal the top N cards of your
/// library, or, if there are fewer than N cards in your library, you may reveal all the cards
/// in your library. If you reveal cards from your library this way, you may cast any of those
/// cards with the same name as this spell without paying their mana costs, then put all
/// revealed cards not cast this way on the bottom of your library in any order.”
///
/// # See also
///
/// 702.60b If a spell has multiple instances of ripple, each triggers separately.
///
/// # Notes
///
/// The triggered ability is the whole of 702.60a. Revealing the top N is the general reveal
/// (`reveal_top`, 701.20a, performed by `r701_20a_reveal_top`): the player may reveal, then
/// picks any of the revealed cards with the same name as this spell to cast without paying
/// their mana costs (118.9, through the general cast during resolution, 608.2g), and the
/// revealed cards not cast this way go on the bottom only after those casts are finished
/// (701.20a's hold, released by `Did<CastDuringResolution>`): a cast returned before it
/// completed (732.1) was not cast this way, so its card goes on the bottom with the rest.
/// No revealed marker exists for a card staying in a hidden zone (701.20a's revealed state
/// is not modelled): the top N cards are the revealed set until they are cast or put on the
/// bottom, and the rest stay clearly on the bottom in the order they were revealed, which
/// is an “any order” the CR allows (401.4). Casting a revealed card goes through the
/// ordinary casting stages (601.2c targets, 601.2f total cost, 601.2h payment): its own
/// additional costs are offered (601.2b), and cost increases and reductions apply to the
/// free cast (118.9d, 601.2f).
#[keyword("702.60/ripple")]
pub fn ripple(n: i32) -> logic::Keyword {
    let count = u32::try_from(n).unwrap_or(0);
    whenever(THIS.provided(CAST), move |_| {
        YOU.may(
            reveal_top(count, LIBRARY).matching(same_name_as(THIS)).then(|revealed| {
                cast_without_paying_objects(revealed.chosen())
                    & put(revealed.not_cast()).on_bottom_of(LIBRARY)
            }),
        )
    })
}
