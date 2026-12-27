use crate::prelude::*;

/// 702.90b
///
/// Damage dealt to a player by a source with infect doesn’t cause that player to lose life. Rather,
/// it causes that source’s controller to give the player that many poison counters. See rule 120.3.
///
/// # Restates
///
/// 120.3b
///
/// Damage dealt to a player by a source with infect causes that source’s controller to give the
/// player that many poison counters.
///
/// 120.3d
///
/// Damage dealt to a creature by a source with wither and/or infect causes that source’s controller
/// to put that many -1/-1 counters on that creature.
#[keyword("702.90/infect", redundant)]
pub fn infect() -> logic::Keyword {
    THIS.instead_of(LOSES_LIFE)
        .put(|damage| put_counters(damage.amount() * POISON).on(damage.recipient()));
    THIS.instead_of(DAMAGE_MARKED)
        .put(|damage| put_counters(damage.amount() * MINUS_ONE_MINUS_ONE).on(damage.recipient()))
}
