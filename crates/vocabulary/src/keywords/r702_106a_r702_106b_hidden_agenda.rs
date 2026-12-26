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
/// No rule file reads this mark yet: the chosen name is recorded by the `MockGame`
/// setup that puts the conspiracy into the command zone (see below), and
/// `r116_2j_turn_conspiracy_face_up` turns it face up.
///
/// 702.106e: “If a player leaves the game, all face-down conspiracy cards controlled by that player
/// must be revealed to all players. At the end of each game, all face-down conspiracy cards must be
/// revealed to all players.” Neither sentence is implemented: no rule reveals face-down
/// conspiracies when their controller leaves or at the end of the game. The game-end case is
/// recorded as an ignored test in `r116_2j_turn_conspiracy_face_up.rs`; the leaving case has no
/// observable post-state in `MockGame`, because `r800_4a` despawns the leaving player's objects.
///
/// The chosen name is recorded on the conspiracy card itself (`HiddenAgendaNames`), set when
/// the card is put into the command zone (a `MockGame` setup’s `.hidden_agenda(..)` placement);
/// secrecy is a physical-game property with no headless counterpart. The linked second ability
/// (“the chosen name”, 702.106d) reads that record through the `chosen_name_of` condition.
/// Turning the card face up is the 116.2j special action.
#[keyword("702.106/hidden-agenda")]
pub fn hidden_agenda() -> logic::Keyword {}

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
