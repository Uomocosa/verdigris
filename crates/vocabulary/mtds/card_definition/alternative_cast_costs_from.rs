use crate::logic;
use crate::terms;

pub fn alternative_cast_costs_from(
    definition: &logic::CardDefinition,
    zone: terms::ZoneName,
) -> Vec<terms::AlternativeCost> {
    definition
        .keywords()
        .filter_map(|keyword| {
            keyword
                .params::<terms::AlternativeCost>()
                .cloned()
                .or_else(|| {
                    keyword.params::<terms::PlotAbility>().map(|ability| ability.cast.clone())
                })
                .or_else(|| {
                    keyword.params::<terms::ForetellAbility>().map(|ability| ability.cast.clone())
                })
                .or_else(|| {
                    keyword
                        .params::<terms::PrototypeAbility>()
                        .map(terms::PrototypeAbility::alternative_cost)
                })
                .or_else(|| {
                    keyword.params::<terms::ImpendingAbility>().map(|ability| ability.cast.clone())
                })
        })
        .filter(|alternative| alternative.from == zone)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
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
        let djinn = cards::creature(
            "Djinn of Fool's Fall",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 4,
                toughness: 3,
            },
        )
        .keyword(keywords::plot(cost![3, U]));
        let from_exile = alternative_cast_costs_from(&djinn, terms::ZoneName::Exile);
        assert_eq!(from_exile.len(), 1);
        assert_eq!(from_exile[0].id, terms::KeywordId("702.170a/plot"));
        assert_eq!(from_exile[0].mana, logic::Cost::default());
        assert!(from_exile[0].condition.is_some());
        let saw_it = cards::instant("Saw It Coming", logic::Cost::default())
            .keyword(keywords::foretell(cost![1, U]));
        let from_exile = alternative_cast_costs_from(&saw_it, terms::ZoneName::Exile);
        assert_eq!(from_exile.len(), 1);
        assert_eq!(from_exile[0].id, terms::KeywordId("702.143a/foretell"));
        assert_eq!(from_exile[0].mana, cost![1, U]);
        assert!(from_exile[0].condition.is_some());
    }
}
