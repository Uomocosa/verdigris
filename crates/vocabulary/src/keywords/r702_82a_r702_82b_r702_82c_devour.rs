use crate::prelude::*;

/// 702.82a
///
/// Devour is a static ability. “Devour N” means “As this object enters, you may sacrifice
/// any number of creatures. This permanent enters with N +1/+1 counters on it for each creature
/// sacrificed this way.”
///
/// 702.82b Some objects have abilities that refer to the number of creatures the permanent
/// devoured. “It devoured” means “sacrificed as a result of its devour ability as it entered the
/// battlefield.”
///
/// 702.82c Devour [quality] is a variant of devour. “Devour [quality] N” means “As this object
/// enters, you may sacrifice any number of [quality] permanents. This permanent enters with N
/// +1/+1 counters on it for each permanent sacrificed this way.”
///
/// # Notes
///
/// 614.12a: the sacrifice choice is made before the permanent enters (`r614_1a_r614_5_r616_1`).
/// 702.82b's "*number* of creatures devoured" is not counted: a permanent that devoured at least
/// one creature becomes `DEVOURED`, so "it devoured a creature" (Hellkite Hatchling) can be
/// written, but "for each creature it devoured" (Skullmulcher) cannot yet. Multiple instances
/// of devour on one permanent are not distinguished yet, as with riot (702.136b).
///
/// The designation 702.82b's abilities identify; it stays until the permanent leaves the
/// battlefield, like renowned (702.112b).
pub const DEVOURED: terms::Designation = terms::Designation("702.82/devoured");

#[must_use]
pub fn devour(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |per| abilities(*per))
}

/// 702.82c: “Devour [quality] N”.
#[must_use]
pub fn devour_quality(n: i32, quality: impl Into<logic::Filter>) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        (terms::KeywordAmount(n), quality.into()),
        abilities_quality,
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.82/devour");

fn abilities(per: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![devouring(per, creature())]
}

fn abilities_quality(params: &(terms::KeywordAmount, logic::Filter)) -> Vec<terms::Modification> {
    modifications![devouring(params.0, params.1.clone())]
}
