use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.14c
///
/// A creature with landwalk can’t be blocked as long as the defending player controls at least one
/// land with the specified land type (as in “islandwalk”), with the specified type or supertype (as
/// in “artifact landwalk”), without the specified type or supertype (as in “nonbasic landwalk”), or
/// with both the specified type or supertype and the specified subtype (as in “snow swampwalk”).
/// (See rule 509, “Declare Blockers Step.”)
#[must_use]
pub fn landwalk(land: logic::Filter) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::LandwalkFilter(land), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.14/landwalk");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.14c/blockers");

fn abilities(keyword: &logic::Keyword) -> Vec<terms::Modification> {
    keyword.params::<terms::LandwalkFilter>().map_or_else(Vec::new, |land| {
        vec![
            THIS.cant_be(card_text::blocked())
                .as_long_as(&terms::arg_ref::DEFENDING_PLAYER.controls((**land).clone()))
                .per(BLOCKERS),
        ]
    })
}
