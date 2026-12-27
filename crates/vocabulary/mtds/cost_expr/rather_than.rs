use crate::logic;
use crate::terms;

pub fn rather_than(cost: logic::CostExpr, _instead_of: terms::ManaCost) -> logic::RatherThan {
    logic::RatherThan {
        mana: cost.mana,
        parts: cost.parts,
        condition: None,
        from: terms::ZoneName::Hand,
        form: terms::CastFormKind::Alternative,
        target: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::{creature, one, pay, sacrifice};
    use crate::cost;
    use crate::terms::MANA_COST;

    use super::rather_than;

    #[test]
    fn test_usage() {
        let builder = rather_than(
            (pay(cost![2, U]) & sacrifice(one(creature()))).into(),
            MANA_COST,
        );
        assert_eq!(builder.mana, cost![2, U]);
        assert_eq!(
            builder.parts,
            vec![crate::terms::CastCostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
    }
}
