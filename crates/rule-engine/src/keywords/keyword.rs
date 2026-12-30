pub use magic_vocabulary::logic::Keyword;

#[cfg(test)]
mod tests {
    use crate::creature;
    use crate::keywords;
    use magic_vocabulary::terms;

    #[test]
    fn test_usage() {
        let keyword = keywords::flying();
        assert_eq!(keyword.id, terms::KeywordId("702.9/flying"));
        assert_eq!(keyword.id, keywords::FLYING);
        assert_eq!(keyword.abilities(), keywords::flying().abilities());
        let enchanted = keywords::enchant(creature());
        assert_eq!(enchanted.id, terms::KeywordId("702.5/enchant"));
        assert_eq!(enchanted, keywords::enchant(creature()));
        assert_ne!(
            enchanted,
            keywords::enchant(magic_vocabulary::card_text::land())
        );
        assert_ne!(enchanted, keyword);
    }
}
