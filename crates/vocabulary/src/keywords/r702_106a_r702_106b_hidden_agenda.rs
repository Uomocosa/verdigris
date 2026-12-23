use crate::prelude::*;

/// 702.106a
///
/// Hidden agenda is a static ability that functions as a conspiracy card with hidden
/// agenda is put into the command zone. “Hidden agenda” means “As you put this conspiracy card
/// into the command zone, turn it face down and secretly choose a card name.”
///
/// 702.106b To secretly choose a card name, note that name on a piece of paper kept with the
/// face-down conspiracy card.
///
/// # Notes
///
/// The chosen name is recorded on the conspiracy card itself (`HiddenAgendaNames`), set when
/// the card is put into the command zone (a `MockGame` setup’s `.hidden_agenda(..)` placement);
/// secrecy is a physical-game property with no headless counterpart. The linked second ability
/// (“the chosen name”, 702.106d) reads that record through the `chosen_name_of` condition.
/// Turning the card face up is the 116.2j special action.
#[must_use]
pub fn hidden_agenda() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.106/hidden-agenda");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::hidden_agenda;

    #[test]
    fn hidden_agenda_ability_matches_its_definition() {
        assert_eq!(
            hidden_agenda().id,
            terms::KeywordId("702.106/hidden-agenda")
        );
        assert_eq!(
            hidden_agenda().abilities(),
            Vec::<terms::Modification>::new()
        );
    }
}
