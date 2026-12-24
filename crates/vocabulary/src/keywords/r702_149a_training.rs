use crate::prelude::*;

/// 702.149a
///
/// Training is a triggered ability. “Training” means “Whenever this creature and at least one other
/// creature with power greater than this creature’s power attack, put a +1/+1 counter on this
/// creature.”
///
/// # Restates
///
/// 702.149b If a creature has multiple instances of training, each triggers separately.
///
/// # Notes
///
/// 702.149c Some creatures with training have abilities that trigger when they train. “When this
/// creature trains” means “When a resolving training ability puts one or more +1/+1 counters on
/// this creature.”
#[must_use]
pub fn training() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.149/training");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(
            ATTACK
                & count(
                    another_creature() & attacking() & power().is(greater_than(power().of(THIS)))
                )
                .is(at_least(1))
        ),
        |_| put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS),
    )]
}
