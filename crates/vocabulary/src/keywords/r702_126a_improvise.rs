use crate::prelude::*;

/// 702.126a
///
/// Improvise is a static ability that functions while the spell with improvise is on the
/// stack. “Improvise” means “For each generic mana in this spell’s total cost, you may tap
/// an untapped artifact you control rather than pay that mana.”
///
/// # Restates
///
/// 702.126b The improvise ability isn’t an additional or alternative cost and applies only
/// after the total cost of the spell with improvise is determined.
///
/// 702.126c Multiple instances of improvise on the same spell are redundant.
///
/// # Notes
///
/// Improvise is not a cost reduction (702.126b): it is a payment option for generic mana
/// only (`THIS.may_pay(GENERIC)`, read by the engine once 601.2f has locked the total in).
/// {C} is not generic (107.4c), so improvise never pays it.
#[must_use]
pub fn improvise() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.126a/improvise");

fn abilities() -> Vec<terms::Modification> {
    vec![
        crate::THIS
            .may_pay(terms::PaidSymbol::Generic)
            .with(terms::CastCostPart::tap_exactly(1, artifact())),
    ]
}
