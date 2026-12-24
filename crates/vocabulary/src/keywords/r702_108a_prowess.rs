use crate::prelude::*;

/// 702.108a Prowess is a triggered ability. “Prowess” means “Whenever you cast a noncreature
/// spell, this creature gets +1/+1 until end of turn.”
#[keyword("702.108/prowess")]
pub fn prowess() -> logic::Keyword {
    let pump = |_| THIS.get(pt!(+1, +1)).until_end_of_turn();
    whenever(YOU.cast(noncreature_spell()), pump)
}
