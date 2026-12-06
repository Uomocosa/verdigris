use crate::prelude::*;

/// 702.135a
///
/// Afterlife is a triggered ability. “Afterlife N” means “When this permanent is put into a
/// graveyard from the battlefield, create N 1/1 white and black Spirit creature tokens with
/// flying.”
///
/// # Restates
///
/// 702.135b If a permanent has multiple instances of afterlife, each triggers separately.
#[must_use]
pub fn afterlife(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.135/afterlife");

#[must_use]
pub(crate) fn spirit_token() -> logic::CardDefinition {
    card! {
        cards::token([WHITE, BLACK]).creature(pt!(1, 1)).subtype(SPIRIT);
        flying(),
    }
}

const SPIRIT_TOKEN_FN: fn() -> logic::CardDefinition = spirit_token;

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    let count = u32::try_from(*n).unwrap_or(0);
    modifications![when(THIS.provided(DIE), move |_| {
        creates(count, SPIRIT_TOKEN_FN).into()
    })]
}
