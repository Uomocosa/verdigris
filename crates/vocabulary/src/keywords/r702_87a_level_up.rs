use crate::prelude::*;

/// 702.87a Level up is an activated ability. “Level up [cost]” means “[Cost]: Put a level counter
/// on this permanent. Activate only as a sorcery.”
///
/// # See also
///
/// 702.87b Each card printed with a level up ability is known as a leveler card. It has a
/// nonstandard layout and includes two level symbols that are themselves keyword abilities. See
/// rule 711, “Leveler Cards.”
///
/// 702.87c Some enchantments have the subtype Class and associated abilities that give them a class
/// level. These are not the same as level up abilities and class levels do not interact with level
/// counters. See rule 716, “Class Cards.”
///
/// # Notes
///
/// 702.87b: the level symbols (rule 711) are separate keyword abilities, not part of this file. The
/// level bands that set a leveler's power and toughness need layer 7b, which is not modelled yet.
#[must_use]
pub fn level_up(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.87/level-up");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![activated(cost, put_counters(1 * LEVEL).on(THIS)).only_as_a_sorcery()]
}
