use crate::terms;

pub fn permanent(cost: &terms::ActivationCost) -> Option<terms::PermanentActivation> {
    cost.actions.iter().find_map(|action| match action {
        terms::CostAction::Permanent(permanent) => Some(*permanent),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::permanent;

    #[test]
    fn test_usage() {
        let untap = terms::ActivationCost::from([terms::CostAction::Permanent(
            terms::PermanentActivation::Untap,
        )]);
        assert_eq!(permanent(&untap), Some(terms::PermanentActivation::Untap));
        assert_eq!(
            permanent(&terms::ActivationCost::from(crate::cost![1])),
            None
        );
    }
}
