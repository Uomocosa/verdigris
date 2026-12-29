use crate::prelude::*;

/// 702.124i
///
/// “Partner with [name]” represents two abilities. It means “You may designate two
/// legendary creature cards as your commander rather than one if each has a ‘partner with [name]’
/// ability with the other’s name” and “When this permanent enters, target player may search their
/// library for a card named [name], reveal it, put it into their hand, then shuffle.”
///
/// # Notes
///
/// The first line writes the first ability: the other commander is a legendary
/// creature card named [name] that itself has partner with, and it must match
/// this card back. Matching back is what makes the name reciprocal: the other
/// card’s own “partner with [its name]” quality asks for a card named [its
/// name], so this card passes it only if the other card named this card
/// (702.124i: “if each has a ‘partner with [name]’ ability with the other’s
/// name”). Deck construction only: this engine has
/// no deck-construction phase — a `MockGame` setup placing two cards in the command
/// zone (`commanders`) is the designation, and it is checked there against what
/// each card wrote (`CardDefinition::may_be_commander_with`), never against this
/// keyword’s id.
///
/// Current printed text (e.g. Ley Weaver): “Partner with Lore Weaver (When this creature enters,
/// target player may put Lore Weaver into their hand from their library, then shuffle.)” — the same
/// search, put into hand and shuffle, without “reveal it”.
///
/// The target player may decline (`Target::may`, 608.2d): declining means no search and no
/// shuffle. The searching player is the target player: the zones are the target player's
/// (`LIBRARY.of(player)`, `HAND.of(player)`), whoever it is, never the controller's.
#[keyword("702.124/partner-with")]
pub fn partner_with(name: &'static str) -> logic::Keyword {
    let named = card_text::conditions::name_is(name);
    THIS.may_be_commander_with(
        logic::Filter::card_type(terms::CardType::Creature)
            & supertype(LEGENDARY)
            & logic::Filter::has_keyword(ID)
            & logic::Filter::from_condition(named),
    )
    .the_other_commander_must_match_too();
    when(THIS.provided(ENTER), |_| {
        target(1, PLAYER).may(|player| {
            search(LIBRARY.of(player))
                .for_(one(named))
                .then(|found| put(found).into(HAND.of(player)))
                & shuffle(LIBRARY.of(player))
        })
    })
}
