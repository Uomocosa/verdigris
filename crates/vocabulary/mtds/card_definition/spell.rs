use crate::logic;

pub fn spell(
    mut definition: logic::CardDefinition,
    effect: impl Into<logic::Effect>,
) -> logic::CardDefinition {
    definition.text.push(logic::Ability::Spell(Box::new(effect.into())));
    definition
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;

    use crate::card_text;

    use crate::creature;

    use super::spell;

    #[test]
    fn test_usage() {
        let definition = cards::instant(
            "Murder",
            logic::Cost {
                generic: 1,
                black: 2,
                ..logic::Cost::default()
            },
        );
        let spell = spell(
            definition,
            card_text::destroy(card_text::target(1, creature())),
        );
        assert_eq!(
            spell.spell_ability(),
            Some(&card_text::destroy(card_text::target(1, creature())))
        );
    }
}
