use crate::logic;
use crate::terms;

pub fn build(cost: logic::Additional) -> terms::Modification {
    terms::Modification::Cost(Box::new(terms::ActionCost {
        id: cost.id,
        instance: 0,
        mana: cost.mana,
        parts: cost.parts,
        from: cost.from,
        when: cost.when,
        repeatable: cost.repeatable,

        rather_than: None,
        condition: None,
        form: terms::CastFormKind::Alternative,
        listed: None,
        turn_up_cost: None,
        target: None,
        to_graveyard_if_not_cast: false,
    }))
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
            terms::Modification::Cost(Box::new(terms::ActionCost::optional(id, cost![1, U])))
        );
        let repeated = build(additional_cost(id).may(pay(cost![1, U])).any_number_of_times());
        assert!(matches!(
            repeated,
            terms::Modification::Cost(ref cost)
                if matches!(&**cost, additional if additional.rather_than.is_none() && (additional.repeatable
                        && additional.when == terms::AdditionalCostWhen::Announced))
        ));
        let sacrificed = build(additional_cost(id).may(sacrifice(one(creature()))));
        assert!(matches!(
            sacrificed,
            terms::Modification::Cost(ref cost)
                if matches!(&**cost, additional if additional.rather_than.is_none() && (additional.mana == crate::logic::Cost::default()
                        && additional.parts
                            == vec![terms::CastCostPart::Sacrifice {
                                count: 1,
                                filter: creature(),
                            }]))
        ));
    }
}
