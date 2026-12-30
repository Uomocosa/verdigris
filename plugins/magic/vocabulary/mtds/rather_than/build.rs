use crate::logic;
use crate::terms;

pub fn build(cost: logic::RatherThan, condition: Option<logic::Condition>) -> terms::Modification {
    terms::Modification::Cost(Box::new(terms::ActionCost {
        pay: cost.pay,
        condition: condition.or(cost.condition),
        form: cost.form,
        target: cost.target,
        ..terms::ActionCost::mana_only(terms::KeywordId(""), logic::Mana::default(), cost.from)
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
                pay: logic::Cost::from(cost![2, U]),
                condition: Some(logic::Condition::True),
                ..terms::ActionCost::mana_only(
                    terms::KeywordId(""),
                    logic::Mana::default(),
                    terms::ZoneName::Hand
                )
            }))
        );
        let from_graveyard = pay(cost![2, U])
            .rather_than(MANA_COST)
            .from(terms::ZoneName::Graveyard)
            .if_(logic::Condition::True);
        assert_eq!(
            from_graveyard,
            terms::Modification::Cost(Box::new(terms::ActionCost {
                pay: logic::Cost::from(cost![2, U]),
                condition: Some(logic::Condition::True),
                ..terms::ActionCost::mana_only(
                    terms::KeywordId(""),
                    logic::Mana::default(),
                    terms::ZoneName::Graveyard
                )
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
                if matches!(&**cost, alternative if alternative.rather_than.is_some() && (alternative.pay.mana == cost![5, U]
                        && alternative.pay.parts
                            == [terms::CostPart::Sacrifice {
                                count: 1,
                                filter: creature(),
                            }]))
        ));
    }
}
