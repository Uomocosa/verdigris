use crate::logic;
use crate::terms;

pub fn build(cost: logic::RatherThan, condition: Option<logic::Condition>) -> terms::Modification {
    terms::Modification::Cost(Box::new(terms::ActionCost {
        id: terms::KeywordId(""),
        instance: 0,
        mana: cost.mana,
        parts: cost.parts,
        condition: condition.or(cost.condition),
        from: Some(cost.from),
        form: cost.form,
        listed: None,
        turn_up_cost: None,
        target: cost.target,
        to_graveyard_if_not_cast: false,

        rather_than: Some(terms::MANA_COST),
        when: terms::AdditionalCostWhen::Announced,
        repeatable: false,
    }))
}

#[cfg(test)]
mod tests {
    use crate::card_text::{creature, one, pay, sacrifice};
    use crate::cost;
    use crate::logic;
    use crate::terms;
    use crate::terms::MANA_COST;

    use super::build;

    #[test]
    fn test_usage() {
        let conditional = build(
            pay(cost![2, U]).rather_than(MANA_COST),
            Some(logic::Condition::True),
        );
        assert_eq!(
            conditional,
            terms::Modification::Cost(Box::new(terms::ActionCost {
                form: terms::CastFormKind::Alternative,
                id: terms::KeywordId(""),
                instance: 0,
                mana: cost![2, U],
                parts: Vec::new(),
                condition: Some(logic::Condition::True),
                from: Some(terms::ZoneName::Hand),
                listed: None,
                turn_up_cost: None,
                target: None,
                to_graveyard_if_not_cast: false,

                rather_than: Some(terms::MANA_COST),
                when: terms::AdditionalCostWhen::Announced,
                repeatable: false,
            }))
        );
        let from_graveyard = pay(cost![2, U])
            .rather_than(MANA_COST)
            .from(terms::ZoneName::Graveyard)
            .if_(logic::Condition::True);
        assert_eq!(
            from_graveyard,
            terms::Modification::Cost(Box::new(terms::ActionCost {
                form: terms::CastFormKind::Alternative,
                id: terms::KeywordId(""),
                instance: 0,
                mana: cost![2, U],
                parts: Vec::new(),
                condition: Some(logic::Condition::True),
                from: Some(terms::ZoneName::Graveyard),
                listed: None,
                turn_up_cost: None,
                target: None,
                to_graveyard_if_not_cast: false,

                rather_than: Some(terms::MANA_COST),
                when: terms::AdditionalCostWhen::Announced,
                repeatable: false,
            }))
        );
        let plain: terms::Modification = pay(cost![2, U]).rather_than(MANA_COST).into();
        assert!(matches!(
            plain,
            terms::Modification::Cost(ref cost)
                if matches!(&**cost, alternative if alternative.rather_than.is_some() && (alternative.condition.is_none()
                        && alternative.from == Some(terms::ZoneName::Hand)))
        ));
        let with_part: terms::Modification =
            pay(cost![5, U]).rather_than(MANA_COST).with(sacrifice(one(creature()))).into();
        assert!(matches!(
            with_part,
            terms::Modification::Cost(ref cost)
                if matches!(&**cost, alternative if alternative.rather_than.is_some() && (alternative.mana == cost![5, U]
                        && alternative.parts
                            == [terms::CastCostPart::Sacrifice {
                                count: 1,
                                filter: creature(),
                            }]))
        ));
    }
}
