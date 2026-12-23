use crate::prelude::*;

/// 702.54a Bloodthirst is a static ability. “Bloodthirst N” means “If an opponent was dealt
/// damage this turn, this permanent enters with N +1/+1 counters on it.”
///
/// # Restates
///
/// 702.54c If an object has multiple instances of bloodthirst, each applies separately.
///
/// # Notes
///
/// 702.54b: Bloodthirst X sums all damage your opponents have been dealt this turn; `enters_with`
/// applies a `Fixed` counter amount only (`zone_lookup/enter_battlefield.rs`), so X is out of
/// scope. 702.54c: each instance applies separately (`per_instance()`); `replacements` lets a
/// source apply a change once per matching instance (`mtds/rules/replacements.rs`).
#[must_use]
pub fn bloodthirst(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n)).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.54/bloodthirst");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![enters_with(n * PLUS_ONE_PLUS_ONE).if_(OPPONENT.was_dealt_damage().this_turn())]
}
