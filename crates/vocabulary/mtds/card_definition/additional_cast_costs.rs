use crate::logic;
use crate::terms;

pub fn additional_cast_costs(definition: &logic::CardDefinition) -> Vec<terms::ActionCost> {
    let mut costs: Vec<terms::ActionCost> = Vec::new();
    for (keyword, current) in logic::Keyword::instances_in_order(definition.keywords().collect()) {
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
        let definition = cards::instant("Burst Lightning", logic::Mana::default())
            .keyword(keywords::kicker(logic::Mana::default()));
        assert_eq!(
            additional_cast_costs(&definition),
            vec![terms::ActionCost::optional(
                terms::KeywordId("702.33a/kicker"),
                logic::Mana::default(),
            )]
        );
    }
}
