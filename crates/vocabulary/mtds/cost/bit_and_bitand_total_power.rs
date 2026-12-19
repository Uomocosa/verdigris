use crate::logic;
use crate::terms;

pub const fn bit_and_bitand_total_power(
    cost: logic::Cost,
    total: terms::TotalPower,
) -> terms::ActivationCost {
    terms::ActivationCost {
        mana: cost,
        permanent: None,
        self_cost: None,
        tap_others: Some(total),
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::bit_and_bitand_total_power;

    #[test]
    fn test_usage() {
        let activation = bit_and_bitand_total_power(cost![2], terms::TotalPower(1));
        assert_eq!(activation.mana, cost![2]);
        assert_eq!(activation.tap_others, Some(terms::TotalPower(1)));
        assert_eq!(activation.permanent, None);
        assert_eq!(activation.self_cost, None);
    }
}
