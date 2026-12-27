use crate::logic;
use crate::terms;

pub fn alternative_cast_cost_from(
    definition: &logic::CardDefinition,
    zone: terms::ZoneName,
) -> Option<terms::AlternativeCost> {
    definition
        .keywords()
        .filter_map(|keyword| keyword.alternative_cost())
        .find(|alternative| alternative.from == zone)
}

#[cfg(test)]
mod tests {
    use crate::card_text::{cards, instant, sorcery};
    use crate::keywords;
    use crate::logic;
    use crate::spell_being_cast;
    use crate::terms;

    use super::alternative_cast_cost_from;

    #[test]
    fn test_usage() {
        let definition = cards::instant("Think Twice", logic::Cost::default())
            .keyword(keywords::flashback(logic::Cost::default()));
        assert_eq!(
            alternative_cast_cost_from(&definition, terms::ZoneName::Graveyard),
            Some(terms::AlternativeCost {
                condition: Some(spell_being_cast().is_a(instant() | sorcery())),
                ..terms::AlternativeCost::mana_only(
                    terms::KeywordId("702.34a/flashback"),
                    logic::Cost::default(),
                    terms::ZoneName::Graveyard,
                )
            })
        );
        assert_eq!(
            alternative_cast_cost_from(&definition, terms::ZoneName::Hand),
            None
        );
    }
}
