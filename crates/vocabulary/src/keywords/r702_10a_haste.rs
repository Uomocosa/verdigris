use crate::prelude::*;

/// 702.10a
///
/// Haste is a static ability.
///
/// # Restates
///
/// 702.10b If a creature has haste, it can attack even if it hasn’t been controlled by its
/// controller continuously since their most recent turn began. (See rule 302.6.)
///
/// 702.10c If a creature has haste, its controller can activate its activated abilities whose cost
/// includes the tap symbol or the untap symbol even if that creature hasn’t been controlled by that
/// player continuously since their most recent turn began. (See rule 302.6.)
///
/// 702.10d Multiple instances of haste on the same creature are redundant.
///
/// # Notes
///
/// Haste waives only `activate::SUMMONING_SICK` (702.10c). The {T}/{Q} scope lives in that
/// restriction's condition (`Activate::PERMANENT_SYMBOLS.is_amount(greater_than(0))` in
/// `r602_5a_activate_ability.rs`), so haste can never widen any other activation.
#[must_use]
pub fn haste() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.10/haste");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.ignores(events::attack::SUMMONING_SICK).when(&attack()),
        THIS.ignores(events::activate::SUMMONING_SICK).when(&activating()),
    ]
}
