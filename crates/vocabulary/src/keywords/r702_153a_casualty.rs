use crate::prelude::*;

/// 702.153a
///
/// Casualty is a keyword that represents two abilities. The first is a static ability
/// that functions while the spell with casualty is on the stack. The second is a
/// triggered ability that functions while the spell with casualty is on the stack.
/// Casualty N means “As an additional cost to cast this spell, you may sacrifice a
/// creature with power N or greater,” and “When you cast this spell, if a casualty cost
/// was paid for it, copy it. If the spell has any targets, you may choose new targets
/// for the copy.” Paying a spell’s casualty cost follows the rules for paying additional
/// costs in rules 601.2b and 601.2f–h.
///
/// # Restates
///
/// 702.153b If a spell has multiple instances of casualty, each is paid separately and
/// triggers based on the payments made for it, not any other instance of casualty.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost::sacrifice`): one
/// `CastCostPart::Sacrifice` part for a creature with power N or greater — the
/// creature’s current power, read by the shared filter at 601.2e, not its printed
/// power. The triggered ability is an intervening-if (603.4) on the paid marker,
/// copying once (`SpellCopyCount::Once`); 707.10c machinery chooses new targets for
/// the copy. Deviation: multiple instances of casualty share this one keyword id, so
/// each instance’s trigger reads the total payments for casualty (702.153b, under
/// `# Restates` above) instead of only its own payments.
#[must_use]
pub fn casualty(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::sacrifice(ID, creature() & power().is(at_least(n))),
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.153a/casualty");

fn abilities() -> Vec<terms::Modification> {
    modifications![when(
        THIS.provided(CAST).if_(logic::Condition::PaidAdditionalCost(ID).of(THIS)),
        |_| copy_spell(terms::SpellCopyCount::Once)
    )]
}
