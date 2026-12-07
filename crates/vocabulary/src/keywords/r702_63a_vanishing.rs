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
/// Only the enters-with replacement (614.1c/122.6) is implemented so far; the upkeep removal and
/// the last-counter-removed sacrifice (702.63a abilities 2 and 3) arrive in 13b/13c.
#[must_use]
pub fn vanishing(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.63/vanishing");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![enters_with(n * TIME)]
}
