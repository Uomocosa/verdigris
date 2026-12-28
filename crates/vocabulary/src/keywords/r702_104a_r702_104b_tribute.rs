use crate::prelude::*;

/// 702.104a
///
/// Tribute is a static ability that functions as the creature with tribute is entering the
/// battlefield. “Tribute N” means “As this creature enters, choose an opponent. That player
/// may put an additional N +1/+1 counters on it as it enters.”
///
/// 702.104b Objects with tribute have triggered abilities that check “if tribute wasn’t paid.”
/// This condition is true if the opponent chosen as a result of the tribute ability didn’t have
/// the creature enter the battlefield with +1/+1 counters as specified by the creature’s tribute
/// ability.
///
/// # Notes
///
/// 614.12a: the opponent is chosen, and that player decides, before the creature enters
/// (`r614_1a_r614_5_r616_1`), through the same `as_enters` choice as devour and read ahead:
/// `opponent.may_have(..)` scales the counters by what that player chose (1 if that player
/// put them on it, 0 if they declined). Whether tribute was paid is recorded under this
/// keyword's id as paid costs are (702.33d) and read back with `tribute_was_paid()`
/// (702.104b), following the permanent that enters (400.7). Multiple instances of tribute on
/// one permanent are distinguished by instance (702.157b), as with riot (702.136b).
#[keyword("702.104/tribute")]
pub fn tribute(n: i32) -> logic::Keyword {
    as_enters(choose_an_opponent())
        .then(|opponent| opponent.may_have(enters_with(n * PLUS_ONE_PLUS_ONE)))
}

/// 702.104b: “if tribute wasn’t paid” — the chosen opponent put the counters on it.
#[must_use]
pub fn tribute_was_paid() -> logic::Condition {
    entering_choice(ID).was_made()
}
