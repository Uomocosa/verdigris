use crate::prelude::*;

/// 702.124m
///
/// “Doctor’s companion” means “You may designate two legendary creature cards as your
/// commander rather than one if one of them is this card and the other is a legendary Time Lord
/// Doctor creature card that has no other creature types.”
///
/// # Notes
///
/// Deck construction only: this engine has no deck-construction phase — a `MockGame` setup placing
/// two cards in the command zone (`commanders`) is the designation, and each card’s partner ability
/// gates which pairs are legal there. No rule file reads this mark yet; the keyword
/// carries no in-game ability.
#[keyword("702.124/doctors-companion")]
pub fn doctors_companion() -> logic::Keyword {}
