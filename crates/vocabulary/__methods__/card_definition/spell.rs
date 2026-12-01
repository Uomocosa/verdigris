use crate::cards;
use crate::logic;
use crate::terms;

pub fn spell(
    mut definition: cards::CardDefinition,
    effect: logic::Effect,
) -> cards::CardDefinition {
    definition.text.push(terms::Ability::Spell(effect));
    definition
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::cards;
    use crate::creature;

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
