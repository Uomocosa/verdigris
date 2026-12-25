use crate::prelude::*;

/// 702.2c
///
/// Any nonzero amount of combat damage assigned to a creature by a source with deathtouch is
/// considered to be lethal damage for the purposes of determining if a proposed combat damage
/// assignment is valid, regardless of that creature’s toughness. See rules 510.1c–d.
#[keyword("702.2/deathtouch", redundant)]
pub fn deathtouch() -> logic::Keyword {
    THIS.counts_as(LETHAL_DAMAGE).when(assigning_combat_damage().greater_than(0))
}
