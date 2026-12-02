use crate::logic;
use crate::terms;

/// 702.5a
///
/// Enchant is a static ability, written “Enchant [object or player].” The enchant ability restricts
/// what an Aura spell can target and what an Aura can enchant.
#[must_use]
pub fn r702_5a_enchant(filter: logic::Filter) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::EnchantFilter(filter), |_| Vec::new())
}

pub const ID: terms::KeywordId = terms::KeywordId("702.5/enchant");
