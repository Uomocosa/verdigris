use crate::logic;

pub fn with(mut cost: logic::RatherThan, part: impl Into<logic::Cost>) -> logic::RatherThan {
    let part = part.into();
    cost.pay = cost.pay & part;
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
        assert_eq!(builder.pay.mana, cost![5, U]);
        assert_eq!(
            builder.pay.parts,
            vec![crate::terms::CostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
    }
}
