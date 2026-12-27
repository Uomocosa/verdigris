use crate::logic;
use crate::terms;

pub fn build(cost: logic::RatherThan, condition: Option<logic::Condition>) -> terms::Modification {
    terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
        terms::AlternativeCost {
            id: terms::KeywordId(""),
            instance: 0,
            mana: cost.mana,
            parts: cost.parts,
            condition: condition.or(cost.condition),
            from: cost.from,
            form: cost.form,
            listed: None,
            turn_up_cost: None,
            target: cost.target,
            to_graveyard_if_not_cast: false,
        },
    ))))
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
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                terms::AlternativeCost {
                    form: terms::CastFormKind::Alternative,
                    id: terms::KeywordId(""),
                    instance: 0,
                    mana: cost![2, U],
                    parts: Vec::new(),
                    condition: Some(logic::Condition::True),
                    from: terms::ZoneName::Hand,
                    listed: None,
                    turn_up_cost: None,
                    target: None,
                    to_graveyard_if_not_cast: false,
                }
            ))))
        );
        let from_graveyard = pay(cost![2, U])
            .rather_than(MANA_COST)
            .from(terms::ZoneName::Graveyard)
            .if_(logic::Condition::True);
        assert_eq!(
            from_graveyard,
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                terms::AlternativeCost {
                    form: terms::CastFormKind::Alternative,
                    id: terms::KeywordId(""),
                    instance: 0,
                    mana: cost![2, U],
                    parts: Vec::new(),
                    condition: Some(logic::Condition::True),
                    from: terms::ZoneName::Graveyard,
                    listed: None,
                    turn_up_cost: None,
                    target: None,
                    to_graveyard_if_not_cast: false,
                }
            ))))
        );
        let plain: terms::Modification = pay(cost![2, U]).rather_than(MANA_COST).into();
        assert!(matches!(
            plain,
            terms::Modification::CastingCost(ref cost)
                if matches!(&**cost, terms::CastingCost::Alternative(alternative)
                    if alternative.condition.is_none()
                        && alternative.from == terms::ZoneName::Hand)
        ));
        let with_part: terms::Modification =
            pay(cost![5, U]).rather_than(MANA_COST).with(sacrifice(one(creature()))).into();
        assert!(matches!(
            with_part,
            terms::Modification::CastingCost(ref cost)
                if matches!(&**cost, terms::CastingCost::Alternative(alternative)
                    if alternative.mana == cost![5, U]
                        && alternative.parts
                            == [terms::CastCostPart::Sacrifice {
                                count: 1,
                                filter: creature(),
                            }])
        ));
    }
}
