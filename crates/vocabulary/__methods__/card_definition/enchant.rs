use crate::cards;
use crate::effects;
use crate::terms;

pub fn enchant(definition: &cards::CardDefinition) -> Option<effects::Filter> {
    definition
        .keywords()
        .find_map(|keyword| keyword.params::<terms::EnchantFilter>().map(effects::Filter::from))
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::creature;
    use crate::terms;

    use super::enchant;

    #[test]
    fn test_usage() {
        let aura = terms::Keyword::from_params(
            terms::KeywordId("test/enchant"),
            terms::EnchantFilter(creature()),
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
