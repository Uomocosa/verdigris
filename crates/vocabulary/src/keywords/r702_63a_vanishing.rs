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
/// 702.63c: each instance contributes its own abilities, but `write_triggered_markers` keeps
/// only the first beginning-of-step trigger of a permanent, so a second instance's upkeep
/// ability is not registered (no card has two instances yet).
///
/// The last-counter trigger reads `Did<RemoveCounters>`; the performer writes it even when the
/// removal took nothing (saturating removal), so an effect removing a time counter from a
/// permanent with none would trigger it too (no such card yet).
#[must_use]
pub fn vanishing(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.63/vanishing");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    // 702.63a: "When the last time counter is removed from this permanent..." is a time
    // counter removal that leaves no time counter.
    let last_time_counter_removed: logic::Definition<events::RemoveCounters> =
        logic::Definition::event::<events::RemoveCounters>()
            & events::RemoveCounters::KIND.is_counter(TIME)
            & counters(TIME).of(events::RemoveCounters::RECIPIENT).is(exactly(0));
    modifications![
        enters_with(n * TIME),
        at(
            beginning_of(UPKEEP).of(YOU).if_(counters(TIME).of(THIS).is(at_least(1))),
            |_| (1 * TIME).removed_from(THIS),
        ),
        when(THIS.provided(last_time_counter_removed), |_| {
            sacrifice_object(THIS)
        }),
    ]
}
