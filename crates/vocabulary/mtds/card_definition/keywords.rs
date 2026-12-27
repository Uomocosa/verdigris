use crate::logic;
use crate::terms;

pub fn keywords(definition: &logic::CardDefinition) -> impl Iterator<Item = logic::Keyword> + '_ {
    let text = std::sync::Arc::new(definition.text.clone());
    let printed =
        definition.text.iter().enumerate().filter_map(move |(index, ability)| match ability {
            logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) => {
                Some(keyword.clone().with_card_text(terms::CardText::at(text.clone(), index)))
            }
            _ => None,
        });
    printed.chain(definition.added_keywords.iter().cloned())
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
        .keyword(flying.clone());
        let collected: Vec<_> = definition_keywords(&definition).collect();
        assert_eq!(collected, vec![flying.clone()]);
        assert_eq!(
            collected[0].card_text.as_ref().map(terms::CardText::all),
            Some(terms::Abilities(definition.text.clone())),
            "each keyword read carries its card's current text and its position in it"
        );
        let added = logic::Keyword::from_plain(terms::KeywordId("test/added"), Vec::new);
        let mut copied = definition;
        copied.added_keywords.push(added.clone());
        let collected: Vec<_> = definition_keywords(&copied).collect();
        assert_eq!(
            collected,
            vec![flying, added],
            "707.2: a keyword added by a copy effect is read after the text's keywords"
        );
        assert!(
            collected[1].card_text.is_none(),
            "702.165c: an added keyword carries no text, so it is never part of text.below()"
        );
    }
}
