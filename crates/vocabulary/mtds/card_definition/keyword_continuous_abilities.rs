use crate::logic;
use crate::terms;

pub fn keyword_continuous_abilities(definition: &logic::CardDefinition) -> Vec<terms::Continuous> {
    logic::Keyword::instances_in_order(definition.keywords().collect())
        .into_iter()
        .flat_map(|(keyword, current)| keyword.abilities_with_instance(current))
        .filter_map(|modification| match modification {
            terms::Modification::Continuous(continuous) => Some(*continuous),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::DESTROY;
    use crate::card_text;
    use crate::creature;
    use crate::logic;
    use crate::terms;

    use super::keyword_continuous_abilities;

    #[test]
    fn test_usage() {
        let keyword = logic::Keyword::from_plain(
            terms::KeywordId("test/umbra"),
            vec![terms::Modification::from(
                card_text::if_(creature()).would(DESTROY).instead(terms::Then::Effects(Vec::new())),
            )],
        );
        let definition = card_text::cards::creature(
            "Grizzly Bears",
            logic::Mana {
                generic: 1,
                green: 1,
                ..logic::Mana::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .keyword(keyword);
        let expected =
            card_text::if_(creature()).would(DESTROY).instead(terms::Then::Effects(Vec::new()));
        assert_eq!(keyword_continuous_abilities(&definition), vec![expected]);
    }
}
