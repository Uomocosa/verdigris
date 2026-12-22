use crate::logic;
use crate::terms;

pub const fn bit_and_bitand_self_cost(
    cost: logic::Cost,
    self_cost: terms::SelfCost,
) -> terms::ActivationCost {
    terms::ActivationCost {
        mana: cost,
        permanent: None,
        self_cost: Some(self_cost),
        tap_others: None,
        return_to_hand: None,
        exile_materials: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::cost;

    use super::bit_and_bitand_self_cost;

    #[test]
    fn test_usage() {
        let activation = bit_and_bitand_self_cost(cost![W], terms::SelfCost::Discard);
        assert_eq!(activation.mana, cost![W]);
        assert_eq!(activation.permanent, None);
        assert_eq!(activation.self_cost, Some(terms::SelfCost::Discard));
    }
}
