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
/// scope. 702.54c: multiple instances on one permanent are not distinguished yet - `replacements`
/// keeps one change per source (`mtds/rules/replacements.rs`) and `ReplacementInstance` equality
/// cannot tell two equal instances apart.
#[must_use]
pub fn bloodthirst(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.54/bloodthirst");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![
        enters_with(n * PLUS_ONE_PLUS_ONE).if_(
            happened(
                DEAL_DAMAGE
                    & (player() & controlled_by(OPPONENT)).of(events::DealDamage::RECIPIENT)
            )
            .this_turn()
        )
    ]
}
