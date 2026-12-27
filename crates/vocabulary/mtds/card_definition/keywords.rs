use crate::logic;
use crate::terms;

pub fn keywords(definition: &logic::CardDefinition) -> impl Iterator<Item = logic::Keyword> + '_ {
    let text = std::sync::Arc::new(definition.text.clone());
    definition.text.iter().enumerate().filter_map(move |(index, ability)| match ability {
        logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) => {
            Some(keyword.clone().with_card_text(terms::CardText::at(text.clone(), index)))
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use super::keywords as definition_keywords;

    #[test]
    fn test_usage() {
        let flying = logic::Keyword::from_plain(terms::KeywordId("test/flying"), Vec::new);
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
        )
        .keyword(flying.clone());
        let collected: Vec<_> = definition_keywords(&definition).collect();
        assert_eq!(collected, vec![flying]);
        assert_eq!(
            collected[0].card_text.as_ref().map(terms::CardText::all),
            Some(terms::Abilities(definition.text.clone())),
            "each keyword read carries its card's current text and its position in it"
        );
    }
}
