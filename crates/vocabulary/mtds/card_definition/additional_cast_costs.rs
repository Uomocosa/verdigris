use crate::logic;
use crate::terms;

pub fn additional_cast_costs(definition: &logic::CardDefinition) -> Vec<terms::AdditionalCost> {
    let mut costs: Vec<terms::AdditionalCost> = Vec::new();
    for keyword in definition.keywords() {
        if let Some(additional) = keyword.additional_cost()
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
