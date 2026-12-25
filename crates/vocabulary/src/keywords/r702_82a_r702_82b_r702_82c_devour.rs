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
/// through the same `as_enters` choice as amplify. The number sacrificed is recorded as
/// `logic::Devoured` on the permanent after it enters (`devoured(..)`, 400.7j), so "for each
/// creature it devoured" can read it. Multiple instances of devour on one permanent are not
/// distinguished yet, as with riot (702.136b): each one would record its own count.
#[keyword(ID)]
pub fn devour(n: i32) -> logic::Keyword {
    as_enters(YOU.may_sacrifice(any_number_of(creature()))).then(move |sacrificed| {
        enters_with(terms::KeywordAmount(n) * sacrificed.count() * PLUS_ONE_PLUS_ONE)
            .with_follow_up(card_text::devoured(sacrificed.count()))
    })
}

/// 702.82c: “Devour [quality] N”.
#[keyword(ID)]
pub fn devour_quality(n: i32, quality: logic::Filter) -> logic::Keyword {
    as_enters(YOU.may_sacrifice(any_number_of(quality))).then(move |sacrificed| {
        enters_with(terms::KeywordAmount(n) * sacrificed.count() * PLUS_ONE_PLUS_ONE)
            .with_follow_up(card_text::devoured(sacrificed.count()))
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.82/devour");
