use crate::logic;
use crate::terms;

pub fn additional_cast_costs(definition: &logic::CardDefinition) -> Vec<terms::AdditionalCost> {
    let mut costs: Vec<terms::AdditionalCost> = Vec::new();
    let mut instances: std::collections::HashMap<terms::KeywordId, u32> =
        std::collections::HashMap::new();
    for keyword in definition.keywords() {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        if let Some(additional) = keyword.additional_cost_with_instance(current)
            && !costs.contains(&additional)
        {
            costs.push(additional);
        }
    }
    costs
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::additional_cast_costs;

    #[test]
    fn test_usage() {
        let definition = cards::instant("Burst Lightning", logic::Cost::default())
            .keyword(keywords::kicker(logic::Cost::default()));
        assert_eq!(
            additional_cast_costs(&definition),
            vec![terms::AdditionalCost::optional(
                terms::KeywordId("702.33a/kicker"),
                logic::Cost::default(),
            )]
        );
    }
}
