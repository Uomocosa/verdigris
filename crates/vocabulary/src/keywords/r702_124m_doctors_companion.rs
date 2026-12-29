use crate::prelude::*;

/// 702.124m
///
/// “Doctor’s companion” means “You may designate two legendary creature cards as your
/// commander rather than one if one of them is this card and the other is a legendary Time Lord
/// Doctor creature card that has no other creature types.”
///
/// # Notes
///
/// The line below writes the other commander’s quality: a legendary creature card
/// with the Time Lord and Doctor creature types (205.3m) and no other creature
/// type, spelled as “not each other creature type” over `CREATURE_TYPES`. It
/// asks for no match back — 702.124m says “if one of them is this card and the
/// other is a legendary Time Lord Doctor creature card that has no other
/// creature types” — so a Doctor with a partner ability of its own still pairs
/// with this card, that other ability simply unused. The Doctor card itself
/// writes no partner quality, which is how the pair check knows the
/// designation needs this card. Deck construction only: this engine
/// has no deck-construction phase — a `MockGame` setup placing two cards in the
/// command zone (`commanders`) is the designation, and it is checked there
/// against what each card wrote (`CardDefinition::may_be_commander_with`), never
/// against this keyword’s id.
#[keyword("702.124/doctors-companion")]
pub fn doctors_companion() -> logic::Keyword {
    let only_time_lord_doctor = CREATURE_TYPES
        .iter()
        .copied()
        .filter(|creature_type| *creature_type != TIME_LORD && *creature_type != DOCTOR)
        .fold(
            logic::Filter::card_type(terms::CardType::Creature)
                & supertype(LEGENDARY)
                & subtype(TIME_LORD)
                & subtype(DOCTOR),
            |quality, creature_type| quality & !subtype(creature_type),
        );
    THIS.may_be_commander_with(only_time_lord_doctor)
}
