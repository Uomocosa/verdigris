use crate::prelude::*;

/// 702.23a
///
/// Rampage is a triggered ability. “Rampage N” means “Whenever this creature becomes blocked, it
/// gets +N/+N until end of turn for each creature blocking it beyond the first.” (See rule 509,
/// “Declare Blockers Step.”)
///
/// 702.23b
///
/// The rampage bonus is calculated only once per combat, when the triggered ability resolves.
/// Adding or removing blockers later in combat won’t change the bonus.
///
/// # Restates
///
/// 702.23c If a creature has multiple instances of rampage, each triggers separately.
#[must_use]
pub fn rampage(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.23/rampage");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(BECOMES_BLOCKED), move |_| {
        let blockers = terms::Amount::from(count(creature_blocking(THIS)));
        let beyond_first =
            terms::Amount::Times(n, Box::new(terms::Amount::Minus(Box::new(blockers), 1)));
        THIS.get(pt!(+beyond_first.clone(), +beyond_first)).until_end_of_turn()
    })]
}
