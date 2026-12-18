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
/// The cost is carried as keyword data (`terms::AdditionalCost`, `repeatable` like
/// multikicker, 702.33c). The linked triggered ability is an intervening-if (603.4) on the
/// paid marker, and its token count is the paid count (`Amount::PaidAdditionalCost`).
/// Deviation: multiple instances of squad share this one keyword id, so each instance's
/// trigger reads the total payments for squad (702.157b, under `# Restates` above) instead of only
/// its own payments.
#[must_use]
pub fn squad(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::mana_only(ID, mana, true),
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.157a/squad");

fn abilities() -> Vec<terms::Modification> {
    modifications![when(
        THIS.provided(ENTER).if_(logic::Condition::PaidAdditionalCost(ID).of(THIS)),
        |_| creates_copy_of(
            terms::Amount::PaidAdditionalCost {
                id: ID,
                of: THIS.into(),
            },
            THIS,
        )
    )]
}
