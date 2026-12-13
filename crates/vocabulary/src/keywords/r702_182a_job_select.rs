use crate::prelude::*;

/// 702.182a Job select is a triggered ability. “Job select” means “When this Equipment enters,
/// create a 1/1 colorless Hero creature token, then attach this Equipment to it.”
#[must_use]
pub fn job_select() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.182/job-select");

#[must_use]
pub(crate) fn hero_token() -> logic::CardDefinition {
    cards::token([]).creature(pt!(1, 1)).subtype(HERO)
}

fn abilities() -> Vec<terms::Modification> {
    modifications![when(THIS.provided(ENTER), |_| {
        creates(1, hero_token).then(|created| attach(THIS).to(created.tokens()))
    })]
}
