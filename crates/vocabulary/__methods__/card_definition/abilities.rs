use crate::terms;

pub fn abilities<const N: usize>(
    mut definition: terms::CardDefinition,
    list: [terms::Ability; N],
) -> terms::CardDefinition {
    definition.text.extend(list);
    definition
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::YOU;
    use crate::another_creature;
    use crate::creature;

    use super::abilities as apply_abilities;

    #[test]
    fn test_usage() {
        let vigilant =
            terms::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let triggered = card_text::whenever(another_creature().enters(), YOU.gain_life(1));
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        let static_ability = card_text::all(creature()).gain(vigilant.clone());
        let definition = apply_abilities(
            definition,
            [
                terms::Ability::from(vigilant.clone()),
                terms::Ability::from(triggered.clone()),
                terms::Ability::from(static_ability.clone()),
            ],
        );
        assert_eq!(definition.keywords().collect::<Vec<_>>(), vec![vigilant]);
        assert_eq!(
            definition.triggered_abilities().cloned().collect::<Vec<_>>(),
            [triggered]
        );
        assert_eq!(
            definition.continuous_abilities().cloned().collect::<Vec<_>>(),
            [static_ability]
        );
    }
}
