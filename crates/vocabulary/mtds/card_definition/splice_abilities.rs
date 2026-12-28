use crate::logic;
use crate::terms;

pub fn splice_abilities(definition: &logic::CardDefinition) -> Vec<terms::SpliceAbility> {
    let mut abilities = Vec::new();
    for keyword in definition.keywords() {
        for modification in keyword.abilities() {
            let terms::Modification::Splice(splice) = &modification else {
                continue;
            };
            if splice.functions_in == Some(terms::ZoneName::Hand) {
                abilities.push(terms::SpliceAbility::new(
                    keyword.id,
                    splice.quality.clone(),
                    splice.cost,
                ));
            }
        }
    }
    abilities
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
        let with_splice = plain.clone().keyword(keywords::splice_onto(
            card_text::subtype(ARCANE),
            cost![1, R],
        ));
        assert_eq!(
            splice_abilities(&with_splice),
            vec![terms::SpliceAbility::new(
                terms::KeywordId("702.47a/splice"),
                card_text::subtype(ARCANE),
                cost![1, R]
            )],
            "702.47a: splice onto Arcane for one generic and one red mana, read from what the keyword wrote"
        );
        let id_only = plain.keyword(logic::Keyword::from_plain(
            terms::KeywordId("702.47a/splice"),
            Vec::new,
        ));
        assert_eq!(
            splice_abilities(&id_only),
            Vec::new(),
            "702.47a: a card carrying only splice's id has no splice ability"
        );
        let _ = logic::Mana::default();
    }
}
