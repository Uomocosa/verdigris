use crate::effects;
use crate::terms;

/// 702.5a
///
/// Enchant is a static ability, written “Enchant [object or player].” The enchant ability restricts
/// what an Aura spell can target and what an Aura can enchant.
#[must_use]
pub fn r702_5a_enchant(filter: effects::Filter) -> terms::Keyword {
    terms::Keyword::from_params(ID, terms::EnchantFilter(filter), |_| Vec::new())
}

pub const ID: terms::KeywordId = terms::KeywordId("702.5/enchant");

#[cfg(test)]
mod tests {
    use crate::creature;
    use crate::terms;

    #[test]
    fn test_usage() {
        let keyword = super::r702_5a_enchant(creature());
        assert_eq!(keyword.id, super::ID);
        assert_eq!(
            keyword.params::<terms::EnchantFilter>(),
            Some(&terms::EnchantFilter(creature()))
        );
        assert_eq!(keyword.abilities(), Vec::new());
    }
}
