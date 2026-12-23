use crate::logic;
use crate::terms;

pub fn bit_and_bitand_self_cost(
    cost: logic::Cost,
    self_cost: terms::SelfCost,
) -> terms::ActivationCost {
    let actions = (cost, self_cost);
    terms::ActivationCost::from(actions)
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::cost;

    use super::bit_and_bitand_self_cost;

    #[test]
    fn test_usage() {
        let activation = bit_and_bitand_self_cost(cost![W], terms::SelfCost::Discard);
        assert_eq!(activation.mana(), cost![W]);
        assert_eq!(activation.permanent(), None);
        assert_eq!(activation.self_cost(), Some(terms::SelfCost::Discard));
    }
}
