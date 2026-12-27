use crate::prelude::*;

/// 702.80a
///
/// Wither is a static ability. Damage dealt to a creature by a source with wither isn’t marked on
/// that creature. Rather, it causes that source’s controller to put that many -1/-1 counters on
/// that creature. See rule 120.3.
///
/// 702.80b
///
/// If an object changes zones before an effect causes it to deal damage, its last known information
/// is used to determine whether it had wither.
///
/// # Restates
///
/// 120.3d
///
/// Damage dealt to a creature by a source with wither and/or infect causes that source’s controller
/// to put that many -1/-1 counters on that creature.
#[keyword("702.80/wither", redundant)]
pub fn wither() -> logic::Keyword {
    THIS.instead_of(DAMAGE_MARKED)
        .put(|damage| put_counters(damage.amount() * MINUS_ONE_MINUS_ONE).on(damage.recipient()))
}
