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
/// No rule file reads this mark yet: the two chosen names are recorded by the
/// `MockGame` setup that puts the conspiracy into the command zone, and
/// `r116_2j_turn_conspiracy_face_up` turns it face up.
///
/// The variant in full: put into the command zone face down with two secretly chosen names,
/// recorded together on the card (`HiddenAgendaNames`); a linked ability referring to “the
/// chosen names” matches either name. The one printed double agenda card, Summoner’s Bond
/// (“Whenever you cast a creature spell with one of the chosen names, you may search … for a
/// creature card with the other chosen name”), also needs the other-name search, which no
/// chosen-name condition can state yet; the two-name storage and matching are covered by the
/// 116.2j tests.
#[keyword("702.106/double-agenda")]
pub fn double_agenda() -> logic::Keyword {}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::double_agenda;

    #[test]
    fn double_agenda_ability_matches_its_definition() {
        assert_eq!(
            double_agenda().id,
            terms::KeywordId("702.106/double-agenda")
        );
        assert_eq!(
            double_agenda().abilities(),
            Vec::<terms::Modification>::new()
        );
    }
}
