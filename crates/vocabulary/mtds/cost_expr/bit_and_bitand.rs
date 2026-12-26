use crate::logic;

pub fn bit_and_bitand(left: logic::CostExpr, right: logic::CostExpr) -> logic::CostExpr {
    logic::CostExpr {
        mana: left.mana.increased_by(right.mana),
        parts: left.parts.into_iter().chain(right.parts).collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::{creature, one, pay, sacrifice};
    use crate::cost;
    use crate::terms;

    use super::bit_and_bitand;

    #[test]
    fn test_usage() {
        let joined = bit_and_bitand(pay(cost![1]).into(), sacrifice(one(creature())).into());
        assert_eq!(joined.mana, cost![1]);
        assert_eq!(
            joined.parts,
            vec![terms::CastCostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
        assert_eq!(
            bit_and_bitand(pay(cost![1]).into(), pay(cost![U]).into()).mana,
            cost![1, U]
        );
    }
}
