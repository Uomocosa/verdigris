use crate::prelude::*;

/// 702.108a Prowess is a triggered ability. “Prowess” means “Whenever you cast a noncreature
/// spell, this creature gets +1/+1 until end of turn.”
#[must_use]
pub fn prowess() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.108/prowess");

fn abilities() -> Vec<terms::Modification> {
    let pump = |_| THIS.get(pt!(+1, +1)).until_end_of_turn();
    modifications![whenever(YOU.cast(noncreature_spell()), pump)]
}
