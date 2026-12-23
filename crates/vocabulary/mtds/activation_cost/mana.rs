use crate::logic;
use crate::terms;

pub fn mana(cost: &terms::ActivationCost) -> logic::Cost {
    cost.actions
        .iter()
        .find_map(|action| match action {
            terms::CostAction::Pay(mana) => Some(*mana),
            _ => None,
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::mana;

    #[test]
    fn test_usage() {
        let activation = terms::ActivationCost::from(cost![2, R]);
        assert_eq!(mana(&activation), cost![2, R]);
        let tap = terms::ActivationCost::from([terms::CostAction::Permanent(
            terms::PermanentActivation::Tap,
        )]);
        assert_eq!(mana(&tap), logic::Cost::default());
    }
}
