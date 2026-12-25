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
/// The cost is an ability of the spell (`Modification::CastingCost`): one
/// `CastCostPart::Sacrifice` part for a creature with power N or greater — the
/// creature’s current power, read by the shared filter at 601.2e, not its printed
/// power. The triggered ability is an intervening-if (603.4) on the paid marker,
/// copying once (`copy(THIS)`); 707.10c machinery chooses new targets for
/// the copy. Each instance is paid and triggers based on only its own payments
/// (702.153b, under `# Restates` above): the instance is stamped onto the cost and this
/// ability's paid reads when the object's keyword list is expanded
/// (`Keyword::abilities_with_instance`), as squad (702.157b).
#[keyword("702.153a/casualty")]
pub fn casualty(n: i32) -> logic::Keyword {
    additional_cost(ID).may(sacrifice(one(creature() & power().is(at_least(n)))));
    when(THIS.provided(CAST).if_(cost(ID).was_paid()), |_| copy(THIS))
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::casualty;

    #[test]
    fn test_usage() {
        let keyword = casualty(2);
        assert_eq!(keyword.id, terms::KeywordId("702.153a/casualty"));
        let additional = keyword.additional_cost().unwrap();
        assert_eq!(additional.id, terms::KeywordId("702.153a/casualty"));
        assert_eq!(additional.mana, logic::Cost::default());
        assert_eq!(additional.when, terms::AdditionalCostWhen::Announced);
        assert!(!additional.repeatable);
        assert_eq!(additional.parts.len(), 1);
    }
}
