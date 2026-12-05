use crate::prelude::*;

/// 702.163a For Mirrodin! is a triggered ability. “For Mirrodin!” means “When this Equipment
/// enters, create a 2/2 red Rebel creature token, then attach this Equipment to it.”
#[must_use]
pub fn for_mirrodin() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.163/for-mirrodin");

#[must_use]
pub(crate) fn rebel_token() -> logic::CardDefinition {
    cards::token([RED]).creature(pt!(2, 2)).subtype(REBEL)
}

fn abilities() -> Vec<terms::Modification> {
    let rebel_creature_token: fn() -> logic::CardDefinition = rebel_token;
    modifications![when(THIS.provided(ENTERS), |_| {
        creates(1, rebel_creature_token.into()).then(|created| attach(THIS).to(created.tokens()))
    })]
}
