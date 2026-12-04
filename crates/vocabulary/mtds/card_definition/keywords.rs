use crate::logic;
use crate::terms;

pub fn keywords(definition: &logic::CardDefinition) -> impl Iterator<Item = logic::Keyword> + '_ {
    definition.text.iter().filter_map(|ability| match ability {
        logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) => Some(keyword.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use super::keywords as definition_keywords;

    #[test]
    fn test_usage() {
        let flying = logic::Keyword::from_plain(terms::KeywordId("test/flying"), |_| Vec::new());
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .keyword(flying.clone());
        assert_eq!(
            definition_keywords(&definition).collect::<Vec<_>>(),
            vec![flying]
        );
    }
}
