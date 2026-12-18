use crate::prelude::*;

/// 702.33c
///
/// Multikicker is a variant of the kicker ability. “Multikicker [cost]” means “You may pay
/// an additional [cost] any number of times as you cast this spell.” A multikicker cost is a kicker
/// cost.
///
/// # Notes
///
/// Like kicker (702.33a) but `repeatable`: the caster is asked again after each payment until
/// they decline, and each payment is one more entry in the spell's paid marker, so
/// `times_kicked` counts them. A card whose kicked parts read “enters with [counters] for
/// each time it was kicked” is not modelled yet: 614.1c “enters with” amounts resolve only
/// fixed amounts today (see the `# Notes` in `events::MoveToZone`), so such a card's counters
/// cannot yet be the paid count.
#[must_use]
pub fn multikicker(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::mana_only(ID, mana, true),
        |_additional_cost| Vec::new(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.33c/multikicker");

/// “If this spell was kicked” (702.33d: a multikicker cost is a kicker cost), read off this
/// spell's paid marker.
#[must_use]
pub fn was_kicked() -> logic::Condition {
    logic::Condition::PaidAdditionalCost(ID).of(THIS)
}

/// “For each time it was kicked” (702.33d), read off this object's paid marker.
#[must_use]
pub fn times_kicked() -> terms::Amount {
    terms::Amount::PaidAdditionalCost {
        id: ID,
        of: THIS.into(),
    }
}
