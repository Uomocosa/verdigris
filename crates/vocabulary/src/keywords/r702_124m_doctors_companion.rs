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
/// type, spelled as “not each other creature type” over `CREATURE_TYPES`. The
/// Doctor card itself writes no partner quality, which is how the pair check
/// knows the designation needs this card. Deck construction only: this engine
/// has no deck-construction phase — a `MockGame` setup placing two cards in the
/// command zone (`commanders`) is the designation, and it is checked there
/// against what each card wrote (`CardDefinition::may_be_commander_with`), never
/// against this keyword’s id. Known bug: if the Doctor card itself writes a
/// partner quality, the pair check wants a match both ways and refuses the pair,
/// missing that 702.124m asks nothing more of the Doctor than that “the other is a
/// legendary Time Lord Doctor creature card that has no other creature types”;
/// fix: let a one-sided match from this ability (and 702.124k) make the pair legal
/// in the pair check. Ignored test:
/// `doctors_companion_may_be_designated_with_a_doctor_that_has_its_own_partner_ability`.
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
