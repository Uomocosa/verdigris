use crate::logic;
use crate::terms;

pub fn companion_condition(definition: &logic::CardDefinition) -> Option<logic::Condition> {
    definition.keyword_modifications().into_iter().find_map(|modification| match modification {
        terms::Modification::RevealCompanion(reveal) => Some(reveal.condition.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        let printed = cards::creature(
            "Grizzly Bears",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .keyword(keywords::companion(logic::Condition::True));
        assert_eq!(
            printed.companion_condition(),
            Some(logic::Condition::True),
            "702.139a: the printed companion condition"
        );
        let id_only = cards::creature(
            "Grizzly Bears",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .keyword(logic::Keyword::from_plain(
            terms::KeywordId("702.139/companion"),
            Vec::new,
        ));
        assert_eq!(
            id_only.companion_condition(),
            None,
            "702.139a: the engine reads what the keyword wrote (reveal this companion), \
             not its id"
        );
    }
}
