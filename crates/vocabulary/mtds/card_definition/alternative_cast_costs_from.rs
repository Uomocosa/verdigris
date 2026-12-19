use crate::logic;
use crate::terms;

pub fn alternative_cast_costs_from(
    definition: &logic::CardDefinition,
    zone: terms::ZoneName,
) -> Vec<terms::AlternativeCost> {
    definition
        .keywords()
        .filter_map(|keyword| keyword.params::<terms::AlternativeCost>().cloned())
        .filter(|alternative| alternative.from == zone)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::alternative_cast_costs_from;

    #[test]
    fn test_usage() {
        let definition = cards::instant("Think Twice", logic::Cost::default())
            .keyword(keywords::flashback(logic::Cost::default()))
            .keyword(keywords::escape(logic::Cost::default(), Vec::new()));
        let from_graveyard = alternative_cast_costs_from(&definition, terms::ZoneName::Graveyard);
        assert_eq!(from_graveyard.len(), 2);
        assert_eq!(from_graveyard[0].id, terms::KeywordId("702.34a/flashback"));
        assert_eq!(from_graveyard[1].id, terms::KeywordId("702.138a/escape"));
        assert_eq!(
            alternative_cast_costs_from(&definition, terms::ZoneName::Hand),
            Vec::new()
        );
    }
}
