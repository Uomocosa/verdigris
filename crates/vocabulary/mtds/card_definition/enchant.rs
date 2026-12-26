use crate::logic;
use crate::terms;

pub fn enchant(definition: &logic::CardDefinition) -> Option<logic::Filter> {
    definition.keywords().find_map(|keyword| {
        if keyword.id != terms::KeywordId("702.5/enchant") {
            return None;
        }
        keyword.params::<(logic::Filter,)>().map(|(filter,)| filter.clone())
    })
}

#[cfg(test)]
mod tests {
    use crate::keywords;
    use crate::logic;

    use crate::creature;

    use super::enchant;

    #[test]
    fn test_usage() {
        let aura = keywords::enchant(creature());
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
