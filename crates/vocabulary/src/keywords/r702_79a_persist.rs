use crate::prelude::*;

/// 702.79a
///
/// Persist is a triggered ability. “Persist” means “When this permanent is put into a graveyard
/// from the battlefield, if it had no -1/-1 counters on it, return it to the battlefield under its
/// owner’s control with a -1/-1 counter on it.”
#[must_use]
pub fn persist() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.79/persist");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        when(
            THIS.provided(DIES).if_(counters(MINUS_ONE_MINUS_ONE).of(THIS).is(exactly(0))),
            |died| {
                put(died.new_object())
                    .into(BATTLEFIELD)
                    .under(OWNER)
                    .with(MINUS_ONE_MINUS_ONE.counters(1))
            },
        )
        .into(),
    ]
}
