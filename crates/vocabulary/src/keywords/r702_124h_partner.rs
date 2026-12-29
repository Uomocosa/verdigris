use crate::prelude::*;

/// 702.124h
///
/// “Partner” means “You may designate two legendary creature cards as your commander
/// rather than one if each of them has partner.”
///
/// # Notes
///
/// The line below writes the other commander’s quality: a legendary creature card
/// that itself has partner, and asks that commander to match this card back —
/// 702.124h says “if each of them has partner”, so both cards must match.
/// Deck construction only: this engine has no
/// deck-construction phase — a `MockGame` setup placing two cards in the command
/// zone (`commanders`) is the designation, and it is checked there against what
/// each card wrote (`CardDefinition::may_be_commander_with`), never against this
/// keyword’s id. 702.124b (both commanders begin in the command zone), 702.124d
/// (independent casting costs and commander damage) and 702.124c (combined color
/// identity) are the commander rules’ own sentences, not this ability’s.
#[keyword("702.124/partner")]
pub fn partner() -> logic::Keyword {
    THIS.may_be_commander_with(
        logic::Filter::card_type(terms::CardType::Creature)
            & supertype(LEGENDARY)
            & logic::Filter::has_keyword(ID),
    )
    .the_other_commander_must_match_too()
}
