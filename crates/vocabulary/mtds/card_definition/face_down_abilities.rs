use crate::logic;
use crate::terms;

pub fn face_down_abilities(definition: &logic::CardDefinition) -> Vec<terms::FaceDownAbility> {
    definition
        .keywords()
        .filter_map(|keyword| {
            let (turn_up_cost,) = *keyword.params::<(logic::Cost,)>()?;
            match keyword.id {
                id if id == terms::KeywordId("702.37a/morph") => {
                    Some(terms::FaceDownAbility::morph(id, turn_up_cost))
                }
                id if id == terms::KeywordId("702.37b/megamorph") => {
                    Some(terms::FaceDownAbility::megamorph(id, turn_up_cost))
                }
                id if id == terms::KeywordId("702.168a/disguise") => {
                    Some(terms::FaceDownAbility::disguise(id, turn_up_cost))
                }
                _ => None,
            }
        })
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
        let with_morph = plain.clone().keyword(keywords::morph(cost![2]));
        assert_eq!(
            face_down_abilities(&with_morph),
            vec![terms::FaceDownAbility::morph(
                terms::KeywordId("702.37a/morph"),
                cost![2]
            )]
        );
        let with_disguise = plain.clone().keyword(keywords::disguise(cost![3, G]));
        assert_eq!(
            face_down_abilities(&with_disguise),
            vec![terms::FaceDownAbility::disguise(
                terms::KeywordId("702.168a/disguise"),
                cost![3, G]
            )],
            "702.168a: disguise reads back with ward {{2}} listed"
        );
        let with_megamorph = plain.keyword(keywords::megamorph(cost![1, G]));
        assert_eq!(
            face_down_abilities(&with_megamorph),
            vec![terms::FaceDownAbility::megamorph(
                terms::KeywordId("702.37b/megamorph"),
                cost![1, G]
            )],
            "702.37b: megamorph reads back with its turned-up counter"
        );
    }
}
