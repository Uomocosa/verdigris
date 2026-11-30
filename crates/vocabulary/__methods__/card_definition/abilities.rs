use crate::abilities;
use crate::cards;

pub fn abilities<const N: usize>(
    mut definition: cards::CardDefinition,
    list: [abilities::Ability; N],
) -> cards::CardDefinition {
    definition.text.extend(list);
    definition
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::abilities;
    use crate::another_creature;
    use crate::cards;
    use crate::creature;
    use crate::keywords;
    use crate::statics;

    use super::abilities as apply_abilities;

    #[test]
    fn test_usage() {
        let vigilant =
            keywords::Keyword::from_plain(keywords::KeywordId("test/vigilance"), |_| Vec::new());
        let triggered = abilities::whenever(another_creature().enters(), YOU.gain_life(1));
        let definition = cards::creature(
            "Grizzly Bears",
            cards::Cost {
                generic: 1,
                green: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        let static_ability = statics::all(creature()).gain(vigilant.clone());
        let definition = apply_abilities(
            definition,
            [
                abilities::Ability::from(vigilant.clone()),
                abilities::Ability::from(triggered.clone()),
                abilities::Ability::from(static_ability.clone()),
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
