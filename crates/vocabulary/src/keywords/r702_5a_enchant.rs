use crate::prelude::*;

/// 702.5a
///
/// Enchant is a static ability, written “Enchant [object or player].” The enchant ability restricts
/// what an Aura spell can target and what an Aura can enchant.
///
/// # Notes
///
/// The filter it restricts to is this keyword's parameter, read back by
/// `CardDefinition::enchant`.
#[keyword(ID)]
pub fn enchant(filter: logic::Filter) -> logic::Keyword {}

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
            keyword.params::<(crate::logic::Filter,)>(),
            Some(&(card_text::creature(),))
        );
        assert_eq!(keyword.abilities(), Vec::new());
    }
}
