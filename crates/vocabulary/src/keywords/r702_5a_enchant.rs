use crate::logic;
use crate::terms;

/// 702.5a
///
/// Enchant is a static ability, written “Enchant [object or player].” The enchant ability restricts
/// what an Aura spell can target and what an Aura can enchant.
#[must_use]
pub fn enchant(filter: logic::Filter) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::EnchantFilter(filter), |_| Vec::new())
}

const ID: terms::KeywordId = terms::KeywordId("702.5/enchant");

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::enchant;

    #[test]
    fn enchant_ability_matches_its_definition() {
        let keyword = enchant(card_text::creature());
        assert_eq!(keyword.id, terms::KeywordId("702.5/enchant"));
        assert_eq!(
            keyword.params::<terms::EnchantFilter>(),
            Some(&terms::EnchantFilter(card_text::creature()))
        );
        assert_eq!(keyword.abilities(), Vec::new());
    }
}
