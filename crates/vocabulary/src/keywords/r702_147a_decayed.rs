use crate::prelude::*;

/// 702.147a Decayed represents a static ability and a triggered ability. “Decayed” means “This
/// creature can’t block” and “When this creature attacks, sacrifice it at end of combat.”
///
/// # Reminder text
///
/// “(It can't block. When it attacks, sacrifice it at end of combat.)”
#[must_use]
pub fn decayed() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.147/decayed");
pub const CANT_BLOCK: logic::RestrictionId = logic::RestrictionId::rule("702.147a/cant-block");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant(block()).per(CANT_BLOCK),
        when(THIS.provided(ATTACKS), |_| {
            delayed(at(the_next(END_OF_COMBAT), |_| sacrifice_object(THIS)))
        }),
    ]
}
