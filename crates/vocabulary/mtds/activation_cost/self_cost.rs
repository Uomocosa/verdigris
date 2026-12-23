use crate::terms;

pub fn self_cost(cost: &terms::ActivationCost) -> Option<terms::SelfCost> {
    cost.actions.iter().find_map(|action| match action {
        terms::CostAction::SelfCost(self_cost) => Some(*self_cost),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::self_cost;

    #[test]
    fn test_usage() {
        let discard =
            terms::ActivationCost::from([terms::CostAction::SelfCost(terms::SelfCost::Discard)]);
        assert_eq!(self_cost(&discard), Some(terms::SelfCost::Discard));
        assert_eq!(
            self_cost(&terms::ActivationCost::from(crate::cost![1])),
            None
        );
    }
}
