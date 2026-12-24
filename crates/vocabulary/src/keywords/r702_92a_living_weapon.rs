use crate::prelude::*;

/// 702.92a Living weapon is a triggered ability. “Living weapon” means “When this Equipment
/// enters, create a 0/0 black Phyrexian Germ creature token, then attach this Equipment to it.”
#[keyword("702.92/living-weapon")]
pub fn living_weapon() -> logic::Keyword {
    when(THIS.provided(ENTER), |_| {
        creates(1, germ_token).then(|created| attach(THIS).to(created.tokens()))
    })
}

#[must_use]
pub(crate) fn germ_token() -> logic::CardDefinition {
    cards::token([BLACK]).creature(pt!(0, 0)).subtype(PHYREXIAN).subtype(GERM)
}
