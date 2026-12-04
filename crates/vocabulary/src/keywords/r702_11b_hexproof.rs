use crate::prelude::*;

/// 702.11b
///
/// “Hexproof” on a permanent means “This permanent can’t be the target of spells or abilities your
/// opponents control.”
#[must_use]
pub fn hexproof() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.11/hexproof");
pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.11b/hexproof");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(targeted())
            .by(spells_or_abilities().your_opponents_control())
            .per(CANT_BE_TARGETED),
    ]
}
