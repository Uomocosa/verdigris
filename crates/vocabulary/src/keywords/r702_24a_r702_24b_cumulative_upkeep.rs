use crate::prelude::*;

/// 702.24a Cumulative upkeep is a triggered ability that imposes an increasing cost on a permanent.
///
/// “Cumulative upkeep [cost]” means “At the beginning of your upkeep, if this permanent is on the
/// battlefield, put an age counter on this permanent. Then you may pay [cost] for each age counter
/// on it. If you don’t, sacrifice it.” If [cost] has choices associated with it, each choice is
/// made separately for each age counter, then either the entire set of costs is paid, or none of
/// them is paid. Partial payments aren’t allowed.
///
/// 702.24b If a permanent has multiple instances of cumulative upkeep, each triggers separately.
/// However, the age counters are not connected to any particular ability; each cumulative upkeep
/// ability will count the total number of age counters on the permanent at the time that ability
/// resolves.
///
/// # Notes
///
/// 702.24b: each instance contributes its own ability, but `write_triggered_markers` keeps only
/// the first beginning-of-step trigger on a permanent
/// (`mtds/characteristics/write_triggered_markers.rs:11-24`), so a second instance's upkeep
/// ability is not registered yet — the same gap fading records (`r702_32a_fading.rs`).
///
/// 702.24a: "If [cost] has choices associated with it, each choice is made separately for each age
/// counter, then either the entire set of costs is paid, or none of them is paid" is not modelled.
/// `Cost` has one `phyrexian: Option<Color>` field and no per-counter choices, so a multiplied
/// Phyrexian or hybrid cost cannot be paid with a different choice for each age counter. Partial
/// payments are not allowed: the whole scaled cost is paid or none of it.
///
/// The age counter resolves as its own instruction before the choice: resolution splits a chain
/// whose last instruction is a may-or-else (`Effect::split_at_may`), and 702.24b's count is read
/// when the pay instruction resolves (608.2h).
#[must_use]
pub fn cumulative_upkeep(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost)).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.24/cumulative_upkeep");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![at(
        beginning_of(UPKEEP).of(YOU).if_(has::<OnBattlefield>().of(THIS)),
        |_| (1 * AGE).on(THIS)
            & YOU.may(pay(cost * counters_of(AGE, THIS))).otherwise(sacrifice_object(THIS)),
    )]
}
