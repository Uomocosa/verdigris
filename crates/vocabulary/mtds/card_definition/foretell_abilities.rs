use crate::logic;
use crate::terms;

pub fn foretell_abilities(definition: &logic::CardDefinition) -> Vec<terms::ForetellAbility> {
    definition
        .keywords()
        .filter(|keyword| keyword.id == terms::KeywordId("702.143a/foretell"))
        .filter_map(|keyword| {
            let (foretell_cost,) = *keyword.params::<(logic::Mana,)>()?;
            let cast = keyword.alternative_cost()?;
            Some(terms::ForetellAbility {
                id: keyword.id,
                foretell_cost,
                cast,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::foretell_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::creature(
            "Grizzly Bears",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(foretell_abilities(&plain), Vec::new());
        let with_foretell = plain.keyword(keywords::foretell(cost![1, U]));
        let abilities = foretell_abilities(&with_foretell);
        assert_eq!(abilities.len(), 1);
        assert_eq!(abilities[0].id, terms::KeywordId("702.143a/foretell"));
        assert_eq!(abilities[0].foretell_cost, cost![1, U]);
        assert_eq!(abilities[0].cast.from, Some(terms::ZoneName::Exile));
        assert_eq!(abilities[0].cast.pay.mana, cost![1, U]);
        assert_eq!(abilities[0].cast.id, terms::KeywordId("702.143a/foretell"));
        assert!(abilities[0].cast.condition.is_some());
    }
}
