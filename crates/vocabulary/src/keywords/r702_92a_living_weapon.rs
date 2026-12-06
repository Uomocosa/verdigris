use crate::prelude::*;

/// 702.92a Living weapon is a triggered ability. “Living weapon” means “When this Equipment
/// enters, create a 0/0 black Phyrexian Germ creature token, then attach this Equipment to it.”
#[must_use]
pub fn living_weapon() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.92/living-weapon");

#[must_use]
pub(crate) fn germ_token() -> logic::CardDefinition {
    cards::token([BLACK]).creature(pt!(0, 0)).subtype(PHYREXIAN).subtype(GERM)
}

const GERM_TOKEN_FN: fn() -> logic::CardDefinition = germ_token;

fn abilities() -> Vec<terms::Modification> {
    modifications![when(THIS.provided(ENTER), |_| {
        creates(1, GERM_TOKEN_FN).then(|created| attach(THIS).to(created.tokens()))
    })]
}
