use crate::cards;
use crate::effects;
use crate::keywords;

pub fn enchant(definition: &cards::CardDefinition) -> Option<effects::Filter> {
    definition
        .keywords()
        .find_map(|keyword| keyword.params::<keywords::EnchantFilter>().map(effects::Filter::from))
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::creature;
    use crate::keywords;

    use super::enchant;

    #[test]
    fn test_usage() {
        let aura = keywords::Keyword::from_params(
            keywords::KeywordId("test/enchant"),
            keywords::EnchantFilter(creature()),
            |_| Vec::new(),
        );
        let definition = cards::CardDefinition::from_enchantment(
            "Holy Strength",
            cards::Cost {
                white: 1,
                ..cards::Cost::default()
            },
        )
        .keyword(aura);
        assert_eq!(enchant(&definition), Some(creature()));
    }
}
