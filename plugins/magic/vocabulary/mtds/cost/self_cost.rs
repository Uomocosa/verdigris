use crate::logic;
use crate::terms;

pub fn self_cost(cost: &logic::Cost) -> Option<terms::SelfCost> {
    cost.parts.iter().find_map(|part| match part {
        terms::CostPart::SelfCost(self_cost) => Some(*self_cost),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::self_cost;

    #[test]
    fn test_usage() {
        let discard = logic::Cost {
            mana: logic::Mana::default(),
            parts: vec![terms::CostPart::SelfCost(terms::SelfCost::Discard)],
        };
        assert_eq!(self_cost(&discard), Some(terms::SelfCost::Discard));
        assert_eq!(self_cost(&logic::Cost::from(crate::cost![1])), None);
    }
}
