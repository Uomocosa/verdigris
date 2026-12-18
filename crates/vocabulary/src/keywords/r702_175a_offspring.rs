use crate::prelude::*;

/// 702.175a
///
/// Offspring represents two abilities. “Offspring [cost]” means “You may pay an additional
/// [cost] as you cast this spell” and “When this permanent enters, if its offspring cost was paid,
/// create a token that’s a copy of it, except it’s 1/1.”
///
/// # Restates
///
/// 702.175b If a spell has multiple instances
/// of offspring, each is paid separately and triggers based on the payments made for it, not any
/// other instances of offspring.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost`), like kicker (702.33a). The
/// linked triggered ability is an intervening-if (603.4) on the paid marker. Deviation:
/// multiple instances of offspring share this one keyword id, so each instance's trigger
/// reads payments for offspring as a whole (702.175b, under `# Restates` above) instead of only its
/// own payment.
#[must_use]
pub fn offspring(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::mana_only(ID, mana, false),
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.175a/offspring");

fn abilities() -> Vec<terms::Modification> {
    modifications![when(
        THIS.provided(ENTER).if_(logic::Condition::PaidAdditionalCost(ID).of(THIS)),
        |_| creates_copy_of(1, THIS).except_power_toughness(pt!(1, 1))
    )]
}
