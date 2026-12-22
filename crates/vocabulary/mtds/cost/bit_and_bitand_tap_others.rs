use crate::logic;
use crate::terms;

pub const fn bit_and_bitand_tap_others(
    cost: logic::Cost,
    tap_others: terms::TapOthers,
) -> terms::ActivationCost {
    terms::ActivationCost {
        mana: cost,
        permanent: None,
        self_cost: None,
        tap_others: Some(tap_others),
        return_to_hand: None,
        exile_materials: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::bit_and_bitand_tap_others;

    #[test]
    fn test_usage() {
        let activation =
            bit_and_bitand_tap_others(cost![2], terms::TapOthers::TotalPower(terms::TotalPower(1)));
        assert_eq!(activation.mana, cost![2]);
        assert_eq!(
            activation.tap_others,
            Some(terms::TapOthers::TotalPower(terms::TotalPower(1)))
        );
        assert_eq!(activation.permanent, None);
        assert_eq!(activation.self_cost, None);
        let station = bit_and_bitand_tap_others(cost![0], terms::TapOthers::OneOther);
        assert_eq!(station.tap_others, Some(terms::TapOthers::OneOther));
    }
}
