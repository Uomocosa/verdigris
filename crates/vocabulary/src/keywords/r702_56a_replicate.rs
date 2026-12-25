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
/// copy count is the paid count (`copy(THIS) * cost(ID).times_paid()`).
/// Each instance is paid and reads only its own payments (702.56b, under `# Restates`
/// above): the instance is stamped onto the cost and this ability's paid reads when the
/// object's keyword list is expanded (`Keyword::abilities_with_instance`), and the paid
/// marker records (keyword id, instance), one entry per payment.
#[must_use]
pub fn replicate(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::optional(ID, mana).any_number_of_times(),
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.56a/replicate");

fn abilities() -> Vec<terms::Modification> {
    modifications![when(THIS.provided(CAST).if_(cost(ID).was_paid()), |_| {
        copy(THIS) * cost(ID).times_paid()
    })]
}
