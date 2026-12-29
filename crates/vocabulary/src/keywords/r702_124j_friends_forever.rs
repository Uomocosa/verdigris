use crate::prelude::*;

/// 702.124j
///
/// “Friends forever” means “You may designate two legendary creature cards as your
/// commander rather than one if each of them has friends forever.”
///
/// # Notes
///
/// The line below writes the other commander’s quality: a legendary creature card
/// that itself has friends forever, and asks that commander to match this card
/// back — 702.124j says “if each of them has friends forever”, so both cards
/// must match. Deck construction only: this engine has no
/// deck-construction phase — a `MockGame` setup placing two cards in the command
/// zone (`commanders`) is the designation, and it is checked there against what
/// each card wrote (`CardDefinition::may_be_commander_with`), never against this
/// keyword’s id. It is a different partner ability from partner (702.124f, 702.124n),
/// so the quality names friends forever, not partner.
#[keyword("702.124/friends-forever")]
pub fn friends_forever() -> logic::Keyword {
    THIS.may_be_commander_with(
        logic::Filter::card_type(terms::CardType::Creature)
            & supertype(LEGENDARY)
            & logic::Filter::has_keyword(ID),
    )
    .the_other_commander_must_match_too()
}
