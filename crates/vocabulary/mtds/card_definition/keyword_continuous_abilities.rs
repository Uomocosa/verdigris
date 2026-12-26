use crate::logic;
use crate::terms;

pub fn keyword_continuous_abilities(definition: &logic::CardDefinition) -> Vec<terms::Continuous> {
    let mut instances: std::collections::HashMap<terms::KeywordId, u32> =
        std::collections::HashMap::new();
    definition
        .keywords()
        .flat_map(|keyword| {
            let instance = instances.entry(keyword.id).or_insert(0);
            let current = *instance;
            *instance = current.saturating_add(1);
            keyword.abilities_with_instance(current)
        })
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
        let keyword = logic::Keyword::from_plain(terms::KeywordId("test/umbra"), || {
            vec![terms::Modification::from(
                card_text::if_a(creature())
                    .would(DESTROY)
                    .instead(terms::Then::Effects(Vec::new())),
            )]
        });
        let definition = card_text::cards::creature(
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
        )
        .keyword(keyword);
        let expected =
            card_text::if_a(creature()).would(DESTROY).instead(terms::Then::Effects(Vec::new()));
        assert_eq!(keyword_continuous_abilities(&definition), vec![expected]);
    }
}
