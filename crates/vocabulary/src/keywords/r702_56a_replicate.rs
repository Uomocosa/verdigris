use crate::prelude::*;

/// 702.56a
///
/// Replicate is a keyword that represents two abilities. The first is a static ability that
/// functions while the spell with replicate is on the stack. The second is a triggered ability
/// that functions while the spell with replicate is on the stack. “Replicate [cost]” means “As
/// an additional cost to cast this spell, you may pay [cost] any number of times” and “When you
/// cast this spell, if a replicate cost was paid for it, copy it for each time its replicate
/// cost was paid. If the spell has any targets, you may choose new targets for any of the
/// copies.” Paying a spell’s replicate cost follows the rules for paying additional costs in
/// rules 601.2b and 601.2f–h.
///
/// # Restates
///
/// 702.56b If a spell has multiple instances of replicate, each is paid separately and triggers
/// based on the payments made for it, not any other instance of replicate.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost`, `repeatable` like squad,
/// 702.157a). The triggered ability is an intervening-if (603.4) on the paid marker, and its
/// copy count is the paid count (`SpellCopyCount::TimesPaid`).
/// Deviation: multiple instances of replicate share this one keyword id, so each instance's
/// trigger reads the total payments for replicate (702.56b, under `# Restates` above) instead of
/// only its own payments.
#[must_use]
pub fn replicate(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::mana_only(ID, mana, true),
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.56a/replicate");

fn abilities() -> Vec<terms::Modification> {
    modifications![when(
        THIS.provided(CAST).if_(logic::Condition::PaidAdditionalCost(ID).of(THIS)),
        |_| copy_spell(terms::SpellCopyCount::TimesPaid(ID))
    )]
}
