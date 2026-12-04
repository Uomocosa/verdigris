use crate::prelude::*;

/// 702.93a
///
/// Undying is a triggered ability. “Undying” means “When this permanent is put into a graveyard
/// from the battlefield, if it had no +1/+1 counters on it, return it to the battlefield under its
/// owner’s control with a +1/+1 counter on it.”
#[must_use]
pub fn undying() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.93/undying");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        when(
            THIS.provided(DIES).if_(counters(PLUS_ONE_PLUS_ONE).of(THIS).is(exactly(0))),
            |died| {
                put(died.new_object()).into(BATTLEFIELD).under(OWNER).with(1 * PLUS_ONE_PLUS_ONE)
            },
        )
        .into(),
    ]
}
