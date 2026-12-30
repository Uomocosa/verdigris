use crate::prelude::*;

/// 702.91a Battle cry is a triggered ability. “Battle cry” means “Whenever this creature attacks,
/// each other attacking creature gets +1/+0 until end of turn.”
///
/// # Restates
///
/// 702.91b If a creature has multiple instances of battle cry, each triggers separately.
#[keyword("702.91/battle-cry")]
pub fn battle_cry() -> logic::Keyword {
    whenever(THIS.provided(ATTACK), |_| {
        each(another(creature()) & attacking()).get(pt!(+1, +0)).until_end_of_turn()
    })
}
