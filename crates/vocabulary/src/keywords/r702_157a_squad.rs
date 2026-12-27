use crate::card_text;
use crate::prelude::*;

/// 702.157a
///
/// Squad is a keyword that represents two linked abilities. The first is a static ability
/// that functions while the creature spell with squad is on the stack. The second is a triggered
/// ability that functions when the creature with squad enters the battlefield. “Squad [cost]” means
/// “As an additional cost to cast this spell, you may pay [cost] any number of times” and “When
/// this creature enters, if its squad cost was paid, create a token that’s a copy of it for each
/// time its squad cost was paid.” Paying a spell’s squad cost follows the rules for paying
/// additional costs in rules 601.2b and 601.2f–h.
///
/// # Restates
///
/// 702.157b If a spell has multiple instances of
/// squad, each is paid separately. If a permanent has multiple instances of squad, each triggers
/// based on the payments made for that squad ability as it was cast, not based on payments for any
/// other instance of squad.
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::Cost`, `repeatable` like
/// multikicker, 702.33c). The linked triggered ability is an intervening-if (603.4) on the
/// paid marker, and its token count is the paid count (`Amount::PaidAdditionalCost`).
/// Each instance is paid and read separately (702.157b, under `# Restates` above): the
/// instance is stamped onto the cost and onto this ability's paid reads when the object's
/// keyword list is expanded (`Keyword::abilities_with_instance`), and the paid marker
/// records (keyword id, instance), one entry per payment.
#[keyword("702.157a/squad")]
pub fn squad(cost: logic::Mana) -> logic::Keyword {
    additional_cost(ID).may(pay(cost)).any_number_of_times();
    when(
        THIS.provided(ENTER).if_(card_text::cost(ID).was_paid()),
        |_| create_copy_of(card_text::cost(ID).times_paid(), THIS),
    )
}
