use crate::THIS;
use crate::events;
use crate::keywords;
use crate::logic;
use crate::terms;

/// 702.9b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. A creature
/// with flying can block a creature with or without flying. (See rule 509, “Declare Blockers Step,”
/// and rule 702.17, “Reach.”)
#[must_use]
pub fn r702_9b_flying() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.9/flying");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.9b/blockers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.as_::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
            .forbid(
                !(events::DeclareBlocker::BLOCKER.has(keywords::flying::ID)
                    | events::DeclareBlocker::BLOCKER.has(keywords::reach::ID)),
            )
            .citing(BLOCKERS),
    ]
}
