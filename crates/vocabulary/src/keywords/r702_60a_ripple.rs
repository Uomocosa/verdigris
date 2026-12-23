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
/// The triggered ability is the whole of 702.60a: it offers to reveal the top N cards, offers
/// the same-named revealed cards as casts without paying their mana costs (118.9, an
/// alternative cost) and puts the rest on the bottom in the order they were revealed, which
/// is an “any order” the CR allows.
#[must_use]
pub fn ripple(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n)).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.60a/ripple");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    let amount = u32::try_from(*n).unwrap_or(0);
    modifications![whenever(THIS.provided(CAST), move |_| card_text::ripple(
        amount
    ))]
}
