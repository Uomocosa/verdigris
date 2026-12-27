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
pub fn enchant(quality: logic::Filter) -> logic::Keyword {}

const ID: terms::KeywordId = terms::KeywordId("702.5/enchant");
