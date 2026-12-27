use crate::logic;

pub fn bit_and_bitand(
    left: logic::CostOrEffect,
    right: logic::CostOrEffect,
) -> logic::CostOrEffect {
    logic::CostOrEffect {
        effect: left.effect & right.effect,
        cost: left.cost & right.cost,
        entering_reveal: left.entering_reveal.or(right.entering_reveal),
        entering_sacrifice: left.entering_sacrifice.or(right.entering_sacrifice),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::{creature, one, pay, sacrifice};
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::bit_and_bitand;

    #[test]
    fn test_usage() {
        let joined = bit_and_bitand(pay(cost![1]), sacrifice(one(creature())));
        let payment: logic::Cost = joined.into();
        assert_eq!(payment.mana, cost![1]);
        assert_eq!(
            payment.parts,
            vec![terms::CostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
    }
}
