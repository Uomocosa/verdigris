use crate::logic;

pub fn bit_and_bitand(
    left: logic::CostOrEffect,
    right: logic::CostOrEffect,
) -> logic::CostOrEffect {
    let conflict = matches!((left.tap_others, right.tap_others), (Some(a), Some(b)) if a != b);
    logic::CostOrEffect {
        effect: left.effect & right.effect,
        cost: if conflict {
            logic::CostExpr::unpayable()
        } else {
            left.cost & right.cost
        },
        tap_others: if conflict {
            None
        } else {
            left.tap_others.or(right.tap_others)
        },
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
        let payment: logic::CostExpr = joined.into();
        assert_eq!(payment.mana, cost![1]);
        assert_eq!(
            payment.parts,
            vec![terms::CastCostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
    }
}
