use crate::terms;

/// A choice a rule asks a player to make: how many to choose, and from which groups
/// (704.5j: the controller of each group of legendary copies chooses one of them).
///
/// The question carries its own choice id (the chooser word's id), so the engine
/// that asks it never has to know which rule is asking.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub id: terms::ChoiceId,
    pub count: u32,
    pub groups: Vec<Vec<terms::Card>>,
}
