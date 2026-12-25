use crate::prelude::*;

/// 702.52a
///
/// Dredge is a static ability that functions only while the card with dredge is in a player’s
/// graveyard. “Dredge N” means “As long as you have at least N cards in your library, if you
/// would draw a card, you may instead mill N cards and return this card from your graveyard to
/// your hand.”
///
/// # See also
///
/// 702.52b A player with fewer cards in their library than the number required by a dredge
/// ability can’t mill any of them this way.
#[keyword("702.52/dredge")]
pub fn dredge(n: i32) -> logic::Keyword {
    if_you()
        .would(DRAW)
        .when(cards_in_library().of(events::Draw::PLAYER).is(at_least(n)))
        .instead(may(vec![
            mill(n),
            put(THIS).from(GRAVEYARD).into(HAND.of(YOU)),
        ]))
        .functions_in(GRAVEYARD)
}
