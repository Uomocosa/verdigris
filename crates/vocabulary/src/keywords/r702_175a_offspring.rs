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
/// The cost is an ability of the spell (`Modification::CastingCost`), like kicker (702.33a).
/// The linked triggered ability is an intervening-if (603.4) on the paid marker. Each
/// instance is paid and triggers based on only its own payment (702.175b, under
/// `# Restates` above): the instance is stamped onto the cost and this ability's paid
/// reads when the object's keyword list is expanded (`Keyword::abilities_with_instance`),
/// as squad (702.157b).
#[keyword("702.175a/offspring")]
pub fn offspring(mana: logic::Cost) -> logic::Keyword {
    additional_cost(ID).may(pay(mana));
    when(THIS.provided(ENTER).if_(cost(ID).was_paid()), |_| {
        creates_copy_of(1, THIS).except_power_toughness(pt!(1, 1))
    })
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::offspring;

    #[test]
    fn test_usage() {
        let keyword = offspring(cost![1, R]);
        assert_eq!(keyword.id, terms::KeywordId("702.175a/offspring"));
        let additional = keyword.additional_cost().unwrap();
        assert_eq!(additional.id, terms::KeywordId("702.175a/offspring"));
        assert_eq!(additional.mana, cost![1, R]);
        assert_eq!(additional.when, terms::AdditionalCostWhen::Announced);
        assert!(!additional.repeatable);
    }
}
