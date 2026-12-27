use crate::prelude::*;

/// 702.71a
///
/// Transfigure is an activated ability. “Transfigure [cost]” means “[Cost], Sacrifice this
/// permanent: Search your library for a creature card with the same mana value as this permanent
/// and put it onto the battlefield. Then shuffle your library. Activate only as a sorcery.”
#[keyword("702.71/transfigure")]
pub fn transfigure(cost: logic::Mana) -> logic::Keyword {
    activated(
        cost & sacrifice(THIS),
        search(LIBRARY.of(YOU))
            .for_(one(
                card_type(CREATURE) & mana_value().is(exactly(mana_value().of(THIS)))
            ))
            .then(|found| put(found).into(BATTLEFIELD.under(YOU)).into())
            & shuffle(LIBRARY.of(YOU)),
    )
    .only_as_a_sorcery()
}
