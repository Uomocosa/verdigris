use crate::prelude::*;

/// 702.53a
///
/// Transmute is an activated ability that functions only while the card with transmute is
/// in a player’s hand. “Transmute [cost]” means “[Cost], Discard this card: Search your library
/// for a card with the same mana value as the discarded card, reveal that card, and put it into
/// your hand. Then shuffle your library. Activate only as a sorcery.”
///
/// # Notes
///
/// 702.53b Although the transmute ability can be activated only if the card is in a player’s hand,
/// it continues to exist while the object is on the battlefield and in all other zones. Therefore
/// objects with transmute will be affected by effects that depend on objects having one or more
/// activated abilities.
///
/// “Reveal that card” (702.53a) is not modelled yet: no revealed marker exists for a card moving
/// to a hidden zone (see `r701_23a_r701_23b_r701_23e_search`).
#[keyword("702.53/transmute")]
pub fn transmute(cost: logic::Mana) -> logic::Keyword {
    activated(
        cost & discard(THIS),
        search(LIBRARY.of(YOU))
            .for_(one(mana_value().is(exactly(mana_value().of(THIS)))))
            .then(|found| put(found).into(HAND.of(YOU)))
            & shuffle(LIBRARY.of(YOU)),
    )
    .functions_in(HAND)
    .only_as_a_sorcery()
}
