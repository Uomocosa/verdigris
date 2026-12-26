use crate::logic;

pub fn with(mut cost: logic::RatherThan, part: impl Into<logic::CostExpr>) -> logic::RatherThan {
    let part = part.into();
    cost.mana = cost.mana.increased_by(part.mana);
    cost.parts.extend(part.parts);
    cost
}

#[cfg(test)]
mod tests {
    use crate::card_text::{creature, one, pay, sacrifice};
    use crate::cost;
    use crate::terms::MANA_COST;

    use super::with;

    #[test]
    fn test_usage() {
        let builder = with(
            pay(cost![5, U]).rather_than(MANA_COST),
            sacrifice(one(creature())),
        );
        assert_eq!(builder.mana, cost![5, U]);
        assert_eq!(
            builder.parts,
            vec![crate::terms::CastCostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
    }
}
