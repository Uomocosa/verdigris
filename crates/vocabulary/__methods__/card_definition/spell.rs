use crate::abilities;
use crate::cards;
use crate::effects;

pub fn spell(
    mut definition: cards::CardDefinition,
    effect: effects::Effect,
) -> cards::CardDefinition {
    definition.text.push(abilities::Ability::Spell(effect));
    definition
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::creature;
    use crate::effects;

    use super::spell;

    #[test]
    fn test_usage() {
        let definition = cards::instant(
            "Murder",
            cards::Cost {
                generic: 1,
                black: 2,
                ..cards::Cost::default()
            },
        );
        let spell = spell(definition, effects::destroy(effects::target(1, creature())));
        assert_eq!(
            spell.spell_ability(),
            Some(&effects::destroy(effects::target(1, creature())))
        );
    }
}
