use crate::logic;
use crate::terms;

pub fn spell_ability(definition: &terms::CardDefinition) -> Option<&logic::Effect> {
    definition.text.iter().find_map(|ability| match ability {
        terms::Ability::Spell(effect) => Some(effect),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;

    use crate::card_text;

    use crate::creature;

    use super::spell_ability;

    #[test]
    fn test_usage() {
        let definition = cards::instant(
            "Murder",
            logic::Cost {
                generic: 1,
                black: 2,
                ..logic::Cost::default()
            },
        )
        .spell(card_text::destroy(card_text::target(1, creature())));
        assert_eq!(
            spell_ability(&definition),
            Some(&card_text::destroy(card_text::target(1, creature())))
        );
    }
}
