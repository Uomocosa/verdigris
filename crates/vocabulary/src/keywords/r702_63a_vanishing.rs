use crate::prelude::*;

/// 702.63a
///
/// Vanishing is a keyword that represents three abilities. “Vanishing N” means “This
/// permanent enters with N time counters on it,” “At the beginning of your upkeep, if this
/// permanent has a time counter on it, remove a time counter from it,” and “When the last time
/// counter is removed from this permanent, sacrifice it.”
///
/// # Restates
///
/// 702.63b Vanishing without a number means “At the beginning of your upkeep, if this permanent
/// has a time counter on it, remove a time counter from it” and “When the last time counter is
/// removed from this permanent, sacrifice it.”
///
/// 702.63c If a permanent has multiple instances of vanishing, each works separately.
///
/// # Notes
///
/// The last-counter trigger reads `Did<RemoveCounters>`; the performer writes it only when a
/// counter was actually removed (122.1: a removal that removes no counter did not remove a
/// counter), so an impossible removal cannot trigger it.
#[must_use]
pub fn vanishing(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.63/vanishing");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![
        enters_with(n * TIME),
        at(
            beginning_of(UPKEEP).of(YOU).if_(counters(TIME).of(THIS).is(at_least(1))),
            |_| remove(1 * TIME).from(THIS),
        ),
        when(THIS.provided(last_counter_removed(TIME)), |_| {
            sacrifice_object(THIS)
        }),
    ]
}
