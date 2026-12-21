use crate::logic;
use crate::terms;

pub fn face_down_abilities(definition: &logic::CardDefinition) -> Vec<terms::FaceDownAbility> {
    definition
        .keywords()
        .filter_map(|keyword| keyword.params::<terms::FaceDownAbility>().cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::face_down_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::creature(
            "Grizzly Bears",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(face_down_abilities(&plain), Vec::new());
        let with_morph = plain.keyword(keywords::morph(cost![2]));
        assert_eq!(
            face_down_abilities(&with_morph),
            vec![terms::FaceDownAbility::morph(
                terms::KeywordId("702.37a/morph"),
                cost![2]
            )]
        );
    }
}
