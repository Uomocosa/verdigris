use crate::logic;
use crate::terms;

pub const fn mul_count(cost: logic::Mana, per: terms::Count) -> terms::CostAmount {
    terms::CostAmount {
        mana: cost,
        per: Some(per),
        paid_with: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::cost;
    use crate::terms;

    use super::mul_count;

    #[test]
    fn test_usage() {
        assert_eq!(
            mul_count(cost![1], terms::Count::Matching(card_text::artifact())),
            terms::CostAmount {
                mana: cost![1],
                per: Some(terms::Count::Matching(card_text::artifact())),
                paid_with: None,
            }
        );
    }
}
