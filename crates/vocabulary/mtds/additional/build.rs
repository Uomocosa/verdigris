use crate::logic;
use crate::terms;

pub fn build(cost: logic::Additional) -> terms::Modification {
    terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
        terms::AdditionalCost {
            id: cost.id,
            instance: 0,
            mana: cost.mana,
            parts: cost.parts,
            from: cost.from,
            when: terms::AdditionalCostWhen::Announced,
            repeatable: cost.repeatable,
        },
    ))))
}

#[cfg(test)]
mod tests {
    use crate::card_text::additional_cost;
    use crate::card_text::creature;
    use crate::card_text::one;
    use crate::card_text::pay;
    use crate::card_text::sacrifice;
    use crate::cost;
    use crate::terms;

    use super::build;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("test/additional");
        let mana = build(additional_cost(id).may(pay(cost![1, U])));
        assert_eq!(
            mana,
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
                terms::AdditionalCost::optional(id, cost![1, U])
            ))))
        );
        let repeated = build(additional_cost(id).may(pay(cost![1, U])).any_number_of_times());
        assert!(matches!(
            repeated,
            terms::Modification::CastingCost(ref cost)
                if matches!(&**cost, terms::CastingCost::Additional(additional)
                    if additional.repeatable
                        && additional.when == terms::AdditionalCostWhen::Announced)
        ));
        let sacrificed = build(additional_cost(id).may(sacrifice(one(creature()))));
        assert!(matches!(
            sacrificed,
            terms::Modification::CastingCost(ref cost)
                if matches!(&**cost, terms::CastingCost::Additional(additional)
                    if additional.mana == crate::logic::Cost::default()
                        && additional.parts
                            == vec![terms::CastCostPart::Sacrifice {
                                count: 1,
                                filter: creature(),
                            }])
        ));
    }
}
