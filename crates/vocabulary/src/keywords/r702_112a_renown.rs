use crate::prelude::*;

/// 702.112a Renown is a triggered ability. “Renown N” means “When this creature deals combat damage
/// to a player, if it isn’t renowned, put N +1/+1 counters on it and it becomes renowned.”
///
/// # See also
///
/// 702.112b Renowned is a designation that has no rules meaning other than to act as a marker that
/// the renown ability and other spells and abilities can identify. Only permanents can be or become
/// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.
/// Renowned is neither an ability nor part of the permanent’s copiable values.
///
/// 702.112c If a creature has multiple instances of renown, each triggers separately. The first
/// such ability to resolve will cause the creature to become renowned, and subsequent abilities
/// will have no effect. (See rule 603.4)
///
/// # Notes
///
/// 702.112b “Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.”
/// Designations are not yet removed when a permanent leaves the battlefield.
#[must_use]
pub fn renown(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.112/renown");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(DEALS_COMBAT_DAMAGE & player().of(recipient())).if_(!THIS.is(RENOWNED)),
        move |_| (n * PLUS_ONE_PLUS_ONE).on(THIS) & THIS.becomes(RENOWNED),
    )]
}
