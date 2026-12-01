use crate::abilities;
use crate::cards;
use crate::terms;

pub fn keywords(definition: &cards::CardDefinition) -> impl Iterator<Item = terms::Keyword> + '_ {
    definition.text.iter().filter_map(|ability| match ability {
        abilities::Ability::Static(abilities::StaticAbility::Keyword(keyword)) => {
            Some(keyword.clone())
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::terms;

    use super::keywords as definition_keywords;

    #[test]
    fn test_usage() {
        let flying = terms::Keyword::from_plain(terms::KeywordId("test/flying"), |_| Vec::new());
        let definition = cards::creature(
            "Grizzly Bears",
            cards::Cost {
                generic: 1,
                green: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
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
