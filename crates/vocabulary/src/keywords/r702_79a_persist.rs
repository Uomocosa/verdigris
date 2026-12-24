use crate::prelude::*;

/// 702.79a
///
/// Persist is a triggered ability. “Persist” means “When this permanent is put into a graveyard
/// from the battlefield, if it had no -1/-1 counters on it, return it to the battlefield under its
/// owner’s control with a -1/-1 counter on it.”
#[keyword("702.79/persist")]
pub fn persist() -> logic::Keyword {
    when(
        THIS.provided(DIE).if_(counters(MINUS_ONE_MINUS_ONE).of(THIS).is(exactly(0))),
        |died| put(died).into(BATTLEFIELD.under(OWNER)).with(1 * MINUS_ONE_MINUS_ONE),
    )
}
