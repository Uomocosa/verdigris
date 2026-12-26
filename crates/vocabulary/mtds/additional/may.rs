use crate::logic;

pub fn may(
    mut additional: logic::Additional,
    paid: impl Into<logic::CostExpr>,
) -> logic::Additional {
    let paid = paid.into();
    additional.mana = paid.mana;
    additional.parts = paid.parts;
    additional
}

#[cfg(test)]
mod tests {
    use crate::card_text::additional_cost;
    use crate::card_text::pay;
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::may;

    #[test]
    fn test_usage() {
        let builder = may(
            additional_cost(terms::KeywordId("test/additional")),
            pay(cost![1, U]),
        );
        assert_eq!(builder.mana, cost![1, U]);
        assert_eq!(builder.parts, Vec::<terms::CastCostPart>::new());
        let _ = logic::Cost::default();
    }
}
