use crate::prelude::*;

/// 702.93a
///
/// Undying is a triggered ability. “Undying” means “When this permanent is put into a graveyard
/// from the battlefield, if it had no +1/+1 counters on it, return it to the battlefield under its
/// owner’s control with a +1/+1 counter on it.”
#[keyword("702.93/undying")]
pub fn undying() -> logic::Keyword {
    when(
        THIS.provided(DIE).if_(counters(PLUS_ONE_PLUS_ONE).of(THIS).is(exactly(0))),
        |died| put(died).into(BATTLEFIELD.under(OWNER)).with(1 * PLUS_ONE_PLUS_ONE),
    )
}
