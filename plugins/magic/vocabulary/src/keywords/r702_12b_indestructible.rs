use crate::prelude::*;

/// 702.12b
///
/// A permanent with indestructible can’t be destroyed. Such permanents aren’t destroyed by lethal
/// damage, and they ignore the state-based action that checks for lethal damage (see rule 704.5g).
#[keyword("702.12/indestructible", redundant)]
pub fn indestructible() -> logic::Keyword {
    THIS.cant_be(destroyed()).per(CANT_BE_DESTROYED)
}

pub const CANT_BE_DESTROYED: logic::RestrictionId =
    logic::RestrictionId::rule("702.12b/indestructible");
