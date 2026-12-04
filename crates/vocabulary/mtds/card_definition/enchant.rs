use crate::logic;
use crate::terms;

pub fn enchant(definition: &logic::CardDefinition) -> Option<logic::Filter> {
    definition
        .keywords()
        .find_map(|keyword| keyword.params::<terms::EnchantFilter>().map(logic::Filter::from))
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::creature;

    use super::enchant;

    #[test]
    fn test_usage() {
        let aura = logic::Keyword::from_params(
            terms::KeywordId("test/enchant"),
            terms::EnchantFilter(creature()),
            |_| Vec::new(),
        );
        let definition = logic::CardDefinition::from_enchantment(
            "Holy Strength",
            logic::Cost {
                white: 1,
                ..logic::Cost::default()
            },
        )
        .keyword(aura);
        assert_eq!(enchant(&definition), Some(creature()));
    }
}
