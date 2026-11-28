use crate::abilities;
use crate::cards;
use crate::effects;

pub fn spell_ability(definition: &cards::CardDefinition) -> Option<&effects::Effect> {
    definition.text.iter().find_map(|ability| match ability {
        abilities::Ability::Spell(effect) => Some(effect),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::creature;
    use crate::effects;

    use super::spell_ability;

    #[test]
    fn test_usage() {
        let definition = cards::instant(
            "Murder",
            cards::Cost {
                generic: 1,
                black: 2,
                ..cards::Cost::default()
            },
        )
        .spell(effects::destroy(effects::target(1, creature())));
        assert_eq!(
            spell_ability(&definition),
            Some(&effects::destroy(effects::target(1, creature())))
        );
    }
}
