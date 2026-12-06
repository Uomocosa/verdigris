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

const REBEL_TOKEN_FN: fn() -> logic::CardDefinition = rebel_token;

fn abilities() -> Vec<terms::Modification> {
    modifications![when(THIS.provided(ENTER), |_| {
        creates(1, REBEL_TOKEN_FN).then(|created| attach(THIS).to(created.tokens()))
    })]
}
