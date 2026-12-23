use crate::terms;

pub fn tap_others(cost: &terms::ActivationCost) -> Option<terms::TapOthers> {
    cost.actions.iter().find_map(|action| match action {
        terms::CostAction::TapOthers(tap_others) => Some(*tap_others),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::tap_others;

    #[test]
    fn test_usage() {
        let station =
            terms::ActivationCost::from([terms::CostAction::TapOthers(terms::TapOthers::OneOther)]);
        assert_eq!(tap_others(&station), Some(terms::TapOthers::OneOther));
        assert_eq!(
            tap_others(&terms::ActivationCost::from(crate::cost![1])),
            None
        );
    }
}
