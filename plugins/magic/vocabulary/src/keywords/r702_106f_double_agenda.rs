use crate::prelude::*;

/// 702.106f
///
/// Double agenda is a variant of the hidden agenda ability. As you put a conspiracy
/// card with double agenda into the command zone, you secretly name two different cards rather
/// than one. You don’t reveal that more than one name was secretly chosen until you reveal the
/// chosen names.
///
/// # Notes
///
/// The ability below is a carrier (`SecretlyChosenNames`): the two names are
/// secretly chosen as the card is put into the command zone at the start of the
/// game (315.2, 905.4), and this engine has no deck-building phase, so that
/// placement is the `MockGame` setup’s `.double_agenda(..)` answer, which records
/// the chosen names on the card (see below). The placement that spawns the card
/// (`spawn_command_zone`) reads what was written here — two names, face down,
/// into the command zone — never this keyword’s id.
/// `r116_2j_turn_conspiracy_face_up` turns it face up.
///
/// “Two different cards” (702.106f) is not enforced anywhere: the setup answers
/// the secret choice directly, and no choice exists that could refuse a repeated
/// name. The recorded names are the ones the setup supplied, up to the two this
/// ability writes.
///
/// The variant in full: put into the command zone face down with two secretly chosen names,
/// recorded together on the card (`HiddenAgendaNames`); a linked ability referring to “the
/// chosen names” matches either name. The one printed double agenda card, Summoner’s Bond
/// (“Whenever you cast a creature spell with one of the chosen names, you may search … for a
/// creature card with the other chosen name”), also needs the other-name search, which no
/// chosen-name condition can state yet; the two-name storage and matching are covered by the
/// tests in `crates/rule-engine/tests/keywords/double_agenda.rs`.
#[keyword("702.106/double-agenda")]
pub fn double_agenda() -> logic::Keyword {
    secretly_choose_names(2).when_put_into(COMMAND_ZONE).face_down()
}
