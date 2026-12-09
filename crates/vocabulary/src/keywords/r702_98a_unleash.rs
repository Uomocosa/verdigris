use crate::prelude::*;

/// 702.98a Unleash is a keyword that represents two static abilities.
///
/// “Unleash” means “You may have this permanent enter with an additional +1/+1 counter on it” and
/// “This permanent can’t block as long as it has a +1/+1 counter on it.”
///
/// # Notes
///
/// 614.12a/616.1e: the controller chooses before the permanent enters; the counter is taken with
/// the move (614.1c, 122.6a). 702.98a: the block restriction reads any +1/+1 counter on the live
/// permanent, not only the counter from unleash; the Datalog legality facts project the current
/// `counters::Counters` of each visible entity.
pub const CANT_BLOCK: logic::RestrictionId = logic::RestrictionId::rule("702.98a/cant-block");

#[must_use]
pub fn unleash() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.98/unleash");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        YOU.may_have(enters_with(1 * PLUS_ONE_PLUS_ONE)),
        THIS.cant(block())
            .as_long_as(&counters(PLUS_ONE_PLUS_ONE).of(THIS).is(at_least(1)))
            .per(CANT_BLOCK),
    ]
}
