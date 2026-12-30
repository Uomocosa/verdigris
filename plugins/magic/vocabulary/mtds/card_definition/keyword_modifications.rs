use crate::logic;
use crate::terms;

pub fn keyword_modifications(definition: &logic::CardDefinition) -> Vec<terms::Modification> {
    let keywords: Vec<logic::Keyword> = definition
        .faces()
        .iter()
        .flat_map(|face| face.text.iter())
        .filter_map(|ability| match ability {
            logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) => Some(keyword.clone()),
            _ => None,
        })
        .collect();
    logic::Keyword::instances_in_order(keywords)
        .into_iter()
        .flat_map(|(keyword, current)| keyword.abilities_with_instance(current))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::keyword_modifications;

    #[test]
    fn test_usage() {
        let plain = cards::sorcery("Well", logic::Mana::default());
        assert_eq!(keyword_modifications(&plain), Vec::new());
        let split = cards::split(
            cards::sorcery("Alive", logic::Mana::default()),
            cards::sorcery("Well", logic::Mana::default()).keyword(keywords::fuse()),
        );
        let modifications = keyword_modifications(&split);
        assert_eq!(modifications.len(), 1);
        assert!(
            modifications.iter().any(|modification| matches!(
                modification,
                terms::Modification::CastBothHalves(both_halves)
                    if both_halves.functions_in == Some(terms::ZoneName::Hand)
            )),
            "702.102a: fuse written on the right half is read from that half"
        );
        assert!(
            split.has_fuse(),
            "702.102a: fuse on either half is on the card"
        );
        assert_eq!(
            split.faces().len(),
            2,
            "709.1: a split card has two printed faces"
        );
        assert_eq!(
            cards::creature(
                "Grizzly Bears",
                logic::Mana::default(),
                terms::PowerToughness {
                    power: 2,
                    toughness: 2
                },
            )
            .faces()
            .len(),
            1,
            "a single-faced card has one printed face"
        );
    }
}
