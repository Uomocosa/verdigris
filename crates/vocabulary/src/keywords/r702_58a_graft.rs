use crate::prelude::*;

/// 702.58a
///
/// Graft represents both a static ability and a triggered ability. “Graft N” means “This
/// permanent enters with N +1/+1 counters on it” and “Whenever another creature enters, if this
/// permanent has a +1/+1 counter on it, you may move a +1/+1 counter from this permanent onto that
/// creature.”
///
/// # Restates
///
/// 702.58b If a permanent has multiple instances of graft, each one works separately.
///
/// # Notes
///
/// 603.4: "if this permanent has a +1/+1 counter on it" is an intervening `if` on the trigger,
/// checked when the creature enters and again as the ability resolves. 603.5: "you may" is the
/// resolution choice of the controller of the graft permanent. 702.58b: each instance is a separate
/// object's ability, so each one triggers and moves its own counter.
#[must_use]
pub fn graft(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.58/graft");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![
        enters_with(n * PLUS_ONE_PLUS_ONE),
        whenever(
            another_creature()
                .provided(ENTER)
                .if_(counters(PLUS_ONE_PLUS_ONE).of(THIS).is(at_least(1))),
            |entered| {
                YOU.may(move_counter(1 * PLUS_ONE_PLUS_ONE).from(THIS).onto(entered.new_object()))
            },
        ),
    ]
}
