use crate::logic;

pub fn bit_and_bitand(
    left: logic::CostOrEffect,
    right: logic::CostOrEffect,
) -> logic::CostOrEffect {
    let conflict = matches!((left.tap_others, right.tap_others), (Some(a), Some(b)) if a != b)
        || matches!((left.self_cost, right.self_cost), (Some(a), Some(b)) if a != b)
        || matches!((left.permanent, right.permanent), (Some(a), Some(b)) if a != b)
        || matches!(
            (&left.exile_materials, &right.exile_materials),
            (Some(a), Some(b)) if a != b
        );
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
        self_cost: if conflict {
            None
        } else {
            left.self_cost.or(right.self_cost)
        },
        permanent: if conflict {
            None
        } else {
            left.permanent.or(right.permanent)
        },
        exile_materials: if conflict {
            None
        } else {
            left.exile_materials.or(right.exile_materials)
        },
        entering_reveal: left.entering_reveal.or(right.entering_reveal),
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
