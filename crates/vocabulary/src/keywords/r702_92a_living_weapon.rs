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

fn abilities() -> Vec<terms::Modification> {
    let phyrexian_germ_token: fn() -> logic::CardDefinition = germ_token;
    modifications![when(THIS.provided(ENTERS), |_| {
        creates(1, phyrexian_germ_token.into()).then(|created| attach(THIS).to(created.tokens()))
    })]
}
