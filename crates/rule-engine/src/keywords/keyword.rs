pub use vocabulary::terms::Keyword;

#[cfg(test)]
mod tests {
    use crate::creature;
    use crate::keywords;
    use vocabulary::terms;

    #[test]
    fn test_usage() {
        let keyword = keywords::flying();
        assert_eq!(keyword.id, keywords::flying::ID);
        assert_eq!(keyword.abilities(), keywords::flying().abilities());
        assert_eq!(keyword.params::<()>(), Some(&()));
        let enchanted = keywords::enchant(creature());
        assert_eq!(enchanted.id, keywords::enchant::ID);
        assert_eq!(
            enchanted.params::<terms::EnchantFilter>(),
            Some(&terms::EnchantFilter(creature()))
        );
        assert_eq!(enchanted, keywords::enchant(creature()));
        assert_ne!(enchanted, keyword);
    }
}
