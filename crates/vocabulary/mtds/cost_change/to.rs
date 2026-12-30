use crate::terms;

pub fn to(cost_change: &terms::CostChange, pattern: terms::CostPattern) -> terms::Continuous {
    terms::Continuous::new(
        cost_change.filter.clone(),
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::CostPattern(pattern),
            change: cost_change.change.clone(),
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::cost;
    use crate::creature;
    use crate::terms;

    use super::to;

    #[test]
    fn test_usage() {
        let ability = to(
            &card_text::all(creature()).costs_more(cost![1]),
            terms::cast(),
        );
        assert_eq!(ability.filter, creature());
    }
}
