use crate::logic;
use crate::terms;

/// A choice a rule asks a player to make about cards.
///
/// Who chooses, how many, and from which groups (704.5j: the controller of
/// each group of legendary copies chooses one of them; a mill that asks: the
/// milling player chooses one of all the permanents). No choice id rides
/// here: a question belongs to the rule that asks it, and the engine stamps
/// that rule's id when it fills the game the rule runs on.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub chooser: logic::Chooser,
    pub count: u32,
    pub groups: Vec<Vec<terms::Card>>,
}
