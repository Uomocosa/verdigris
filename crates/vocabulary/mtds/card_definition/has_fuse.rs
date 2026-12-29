use crate::logic;
use crate::terms;

pub fn has_fuse(definition: &logic::CardDefinition) -> bool {
    definition.keyword_modifications().iter().any(|modification| {
        matches!(
            modification,
            terms::Modification::CastBothHalves(both_halves)
                if both_halves.functions_in == Some(terms::ZoneName::Hand)
        )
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
        let printed = cards::split(
            cards::sorcery("Alive", logic::Mana::default()),
            cards::sorcery("Well", logic::Mana::default()).keyword(keywords::fuse()),
        );
        assert!(printed.is_split(), "709.1");
        assert!(!printed.is_double_faced(), "709.1 is not 712.1");
        assert_eq!(printed.front().name.as_str(), "Alive");
        assert_eq!(printed.back().map(|face| face.name.as_str()), Some("Well"));
        assert_eq!(
            printed.names().iter().map(|name| name.as_str()).collect::<Vec<_>>(),
            vec!["Alive", "Well"],
            "709.4a: two names, either may be chosen, not both"
        );
        assert!(
            printed.has_fuse(),
            "702.102a: fuse printed on either half is on the card"
        );
        let id_only = cards::split(
            cards::sorcery("Alive", logic::Mana::default()),
            cards::sorcery("Well", logic::Mana::default()).keyword(logic::Keyword::from_plain(
                terms::KeywordId("702.102a/fuse"),
                Vec::new,
            )),
        );
        assert!(
            !id_only.has_fuse(),
            "702.102a: the engine reads what fuse wrote (cast both halves in hand), not its id"
        );
    }
}
