use crate::logic;
use crate::terms;

pub fn additional_cast_costs(definition: &logic::CardDefinition) -> Vec<terms::AdditionalCost> {
    definition
        .keywords()
        .filter_map(|keyword| keyword.params::<terms::AdditionalCost>().cloned())
        .collect()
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
            vec![terms::AdditionalCost::mana_only(
                terms::KeywordId("702.33a/kicker"),
                logic::Cost::default(),
                false,
            )]
        );
    }
}
