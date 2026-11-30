use crate::abilities;
use crate::cards;
use crate::keywords;

pub fn keywords(
    definition: &cards::CardDefinition,
) -> impl Iterator<Item = keywords::Keyword> + '_ {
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
    use crate::keywords;

    use super::keywords as definition_keywords;

    #[test]
    fn test_usage() {
        let flying =
            keywords::Keyword::from_plain(keywords::KeywordId("test/flying"), |_| Vec::new());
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
