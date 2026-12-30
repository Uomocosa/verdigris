use crate::logic;

pub fn bit_and_bitand_cost_or_effect(
    cost: logic::Cost,
    action: logic::CostOrEffect,
) -> logic::Cost {
    let mut joined = cost;
    joined.mana = joined.mana.increased_by(action.cost.mana);
    joined.parts.extend(action.cost.parts);
    joined
}

#[cfg(test)]
mod tests {
    use crate::card_text::{creature, one, pay, sacrifice};
    use crate::cost;

    use super::bit_and_bitand_cost_or_effect;

    #[test]
    fn test_usage() {
        let joined =
            bit_and_bitand_cost_or_effect(pay(cost![1]).into(), sacrifice(one(creature())));
        assert_eq!(joined.mana, cost![1]);
        assert_eq!(
            joined.parts,
            vec![crate::terms::CostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
    }
}
