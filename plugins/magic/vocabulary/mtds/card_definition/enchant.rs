use crate::logic;
use crate::terms;

pub fn enchant(definition: &logic::CardDefinition) -> Option<logic::Filter> {
    definition
        .keywords()
        .flat_map(|keyword| keyword.abilities())
        .filter_map(|modification| match modification {
            terms::Modification::Targets(quality) => Some(quality),
            _ => None,
        })
        .reduce(|all, quality| all & quality)
}

#[cfg(test)]
mod tests {
    use crate::card_text::land;
    use crate::creature;
    use crate::keywords;
    use crate::logic;

    use super::enchant;

    #[test]
    fn test_usage() {
        let aura = keywords::enchant(creature());
        let definition = logic::CardDefinition::from_enchantment(
            "Holy Strength",
            logic::Mana {
                white: 1,
                ..logic::Mana::default()
            },
        )
        .keyword(aura);
        assert_eq!(enchant(&definition), Some(creature()));

        let plain = logic::CardDefinition::from_enchantment(
            "Holy Strength",
            logic::Mana {
                white: 1,
                ..logic::Mana::default()
            },
        );
        assert_eq!(enchant(&plain), None);

        let twice = plain.keyword(keywords::enchant(creature())).keyword(keywords::enchant(land()));
        assert_eq!(enchant(&twice), Some(creature() & land()));
    }
}
