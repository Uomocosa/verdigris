use crate::prelude::*;

/// 702.71a
///
/// Transfigure is an activated ability. “Transfigure [cost]” means “[Cost], Sacrifice this
/// permanent: Search your library for a creature card with the same mana value as this permanent
/// and put it onto the battlefield. Then shuffle your library. Activate only as a sorcery.”
#[must_use]
pub fn transfigure(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.71/transfigure");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![
        activated(
            cost & sacrifice_this(),
            YOU.search(
                1,
                LIBRARY.of(YOU),
                card_type(terms::CardType::Creature)
                    & mana_value().is(exactly(mana_value().of(THIS))),
                BATTLEFIELD.under(terms::arg_ref::YOU)
            ) & YOU.shuffle()
        )
        .only_as_a_sorcery()
    ]
}
