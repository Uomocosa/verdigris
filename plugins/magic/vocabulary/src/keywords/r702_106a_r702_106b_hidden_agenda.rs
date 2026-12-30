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
/// The ability below is a carrier (`SecretlyChosenNames`): the choice is made as
/// the card is put into the command zone at the start of the game (315.2, 905.4),
/// before any priority, and this engine has no deck-building phase, so that
/// placement is the `MockGame` setup’s `.hidden_agenda(..)` answer, which records
/// the chosen name on the card (see below). The placement that spawns the card
/// (`spawn_command_zone`) reads what was written here — one name, face down, into
/// the command zone — never this keyword’s id: a card carrying only the id string
/// is not turned face down, and only the first secretly chosen name counts.
/// `r116_2j_turn_conspiracy_face_up` turns it face up.
///
/// 702.106d: “Hidden agenda and another ability of the object with hidden agenda
/// that refers to “the chosen name” are linked. The second ability refers only to
/// the card name chosen as a result of that object’s hidden agenda ability.” The
/// linked ability reads the recorded name through the `chosen_name_of` condition
/// (see below); no second name can be chosen by this ability (702.106a: “a card
/// name”).
///
/// 702.106e: “If a player leaves the game, all face-down conspiracy cards controlled by that player
/// must be revealed to all players. At the end of each game, all face-down conspiracy cards must be
/// revealed to all players.” Both sentences are implemented where the moments happen:
/// `r104_1_game_ends` reveals every face-down conspiracy when the game is over, and
/// `r800_4a_priority_of_a_player_who_left` reveals a leaving player's first, before their objects
/// leave the game. Revealing removes the `FACE_DOWN_CONSPIRACY` designation and writes
/// `Did<TurnFaceUp>` (the same outcome `r116_2j_turn_conspiracy_face_up` writes), so the leaving
/// case is observable in `MockGame` even though the card then leaves with its owner.
///
/// The chosen name is recorded on the conspiracy card itself (`HiddenAgendaNames`), set when
/// the card is put into the command zone (a `MockGame` setup’s `.hidden_agenda(..)` placement);
/// secrecy is a physical-game property with no headless counterpart. Turning the card face up
/// is the 116.2j special action.
#[keyword("702.106/hidden-agenda")]
pub fn hidden_agenda() -> logic::Keyword {
    secretly_choose_names(1).when_put_into(COMMAND_ZONE).face_down()
}
