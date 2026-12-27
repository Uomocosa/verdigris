use crate::logic;
use crate::terms;

pub fn companion_abilities(definition: &logic::CardDefinition) -> Vec<logic::Condition> {
    definition
        .keywords()
        .filter(|keyword| keyword.id == terms::KeywordId("702.139/companion"))
        .filter_map(|keyword| {
            keyword.params::<(logic::Condition,)>().map(|(condition,)| condition.clone())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::companion_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::creature(
            "Grizzly Bears",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(companion_abilities(&plain), Vec::<logic::Condition>::new());
        let with_companion = plain.keyword(keywords::companion(logic::Condition::True));
        assert_eq!(
            companion_abilities(&with_companion),
            vec![logic::Condition::True]
        );
    }
}
