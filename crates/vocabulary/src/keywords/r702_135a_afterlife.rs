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
#[keyword("702.135/afterlife")]
pub fn afterlife(n: i32) -> logic::Keyword {
    when(THIS.provided(DIE), move |_| creates(n, spirit_token))
}

#[must_use]
pub(crate) fn spirit_token() -> logic::CardDefinition {
    card! {
        cards::token([WHITE, BLACK]).creature(pt!(1, 1)).subtype(SPIRIT);
        flying(),
    }
}
