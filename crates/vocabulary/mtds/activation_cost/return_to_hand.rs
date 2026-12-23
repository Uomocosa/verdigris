use crate::logic;
use crate::terms;

pub fn return_to_hand(cost: &terms::ActivationCost) -> Option<logic::Filter> {
    cost.actions.iter().find_map(|action| match action {
        terms::CostAction::ReturnToHand(filter) => Some(filter.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::return_to_hand;

    #[test]
    fn test_usage() {
        let filter = card_text::creature();
        let ninjutsu =
            terms::ActivationCost::from([terms::CostAction::ReturnToHand(filter.clone())]);
        assert_eq!(return_to_hand(&ninjutsu), Some(filter));
        assert_eq!(
            return_to_hand(&terms::ActivationCost::from(crate::cost![1])),
            None
        );
    }
}
