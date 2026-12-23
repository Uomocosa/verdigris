use crate::logic;
use crate::terms;

pub fn splice_abilities(definition: &logic::CardDefinition) -> Vec<terms::SpliceAbility> {
    definition
        .keywords()
        .filter_map(|keyword| keyword.params::<terms::SpliceAbility>().cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::ARCANE;
    use crate::card_text;
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::splice_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::instant("Glacial Ray", cost![R]);
        assert_eq!(splice_abilities(&plain), Vec::new());
        let with_splice = plain.keyword(keywords::splice_onto(
            card_text::subtype(ARCANE),
            cost![1, R],
        ));
        assert_eq!(
            splice_abilities(&with_splice),
            vec![terms::SpliceAbility::new(
                terms::KeywordId("702.47a/splice"),
                card_text::subtype(ARCANE),
                cost![1, R]
            )]
        );
        let _ = logic::Cost::default();
    }
}
