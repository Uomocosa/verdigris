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
/// 614.12a: the sacrifice choice is made before the permanent enters (`r614_1a_r614_5_r616_1`),
/// through the same `as_enters` choice as amplify. The number sacrificed is recorded under
/// this keyword's id as paid costs are (702.33d) and read back with `creatures_devoured()`
/// (702.82b), following the permanent that enters (400.7). Multiple instances of devour on
/// one permanent are distinguished by instance (702.157b), as with riot (702.136b).
#[keyword(ID)]
pub fn devour(n: i32) -> logic::Keyword {
    devouring(n, creature())
}

/// 702.82c: “Devour [quality] N”.
#[keyword(ID)]
pub fn devour_quality(n: i32, quality: logic::Filter) -> logic::Keyword {
    devouring(n, quality)
}

/// 702.82b: “the number of creatures it devoured”.
#[must_use]
pub fn creatures_devoured() -> terms::Amount {
    entering_choice(ID).count()
}

fn devouring(n: i32, quality: logic::Filter) -> terms::Replacement {
    as_enters(YOU.may(sacrifice(any_number_of(quality))))
        .then(|sacrificed| enters_with(n * sacrificed.count() * PLUS_ONE_PLUS_ONE))
}

const ID: terms::KeywordId = terms::KeywordId("702.82/devour");
