use crate::prelude::*;

/// 702.83a Exalted is a triggered ability. “Exalted” means “Whenever a creature you control attacks
/// alone, that creature gets +1/+1 until end of turn.”
///
/// # Restates
///
/// 702.83b A creature “attacks alone” if it’s the only creature declared as an attacker in a given
/// combat phase. See rule 506.5.
#[keyword("702.83/exalted")]
pub fn exalted() -> logic::Keyword {
    whenever(
        (creature() & controlled_by(YOU)).provided(ATTACK_ALONE),
        |attack| attack.attacker().get(pt!(+1, +1)).until_end_of_turn(),
    )
}
