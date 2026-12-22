use crate::logic;
use crate::terms;

pub const fn bit_and_bitand_permanent_activation(
    cost: logic::Cost,
    permanent: terms::PermanentActivation,
) -> terms::ActivationCost {
    terms::ActivationCost {
        mana: cost,
        permanent: Some(permanent),
        self_cost: None,
        tap_others: None,
        return_to_hand: None,
        exile_materials: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::cost;

    use super::bit_and_bitand_permanent_activation;

    #[test]
    fn test_usage() {
        let activation =
            bit_and_bitand_permanent_activation(cost![2, R], terms::PermanentActivation::Untap);
        assert_eq!(activation.mana, cost![2, R]);
        assert_eq!(
            activation.permanent,
            Some(terms::PermanentActivation::Untap)
        );
    }
}
