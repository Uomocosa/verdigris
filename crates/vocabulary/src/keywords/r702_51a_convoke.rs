use crate::prelude::*;

/// 702.51a
///
/// Convoke is a static ability that functions while the spell with convoke is on the stack.
/// “Convoke” means “For each colored mana in this spell’s total cost, you may tap an untapped
/// creature of that color you control rather than pay that mana. For each generic mana in
/// this spell’s total cost, you may tap an untapped creature you control rather than pay
/// that mana.”
///
/// # Restates
///
/// 702.51b The convoke ability isn’t an additional or alternative cost and applies only
/// after the total cost of the spell with convoke is determined.
///
/// 702.51c A creature tapped to pay for mana in a spell’s total cost this way is said to
/// have “convoked” that spell.
///
/// 702.51d Multiple instances of convoke on the same spell are redundant.
///
/// # Notes
///
/// Convoke is not a cost reduction (702.51b): it is a payment option. Each colored mana
/// (a hybrid symbol is colored, 107.4e) is paid by a creature of one of its colors, each
/// generic mana by any creature (`THIS.may_pay(..).with(..)`, read by the engine once 601.2f
/// has locked the total in). A granted convoke is read from the spell's characteristics the
/// same way. "Convoked" (702.51c) is not modelled: no card reads it yet.
#[must_use]
pub fn convoke() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.51a/convoke");

fn abilities() -> Vec<terms::Modification> {
    vec![
        crate::THIS
            .may_pay(terms::PaidSymbol::Colored)
            .with(terms::CastCostPart::tap_exactly(1, creature())),
        crate::THIS
            .may_pay(terms::PaidSymbol::Generic)
            .with(terms::CastCostPart::tap_exactly(1, creature())),
    ]
}
