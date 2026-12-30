use crate::terms;

/// A choice a rule asks a player to make: how many to choose, and from which groups
/// (704.5j: the controller of each group of legendary copies chooses one of them).
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub count: u32,
    pub groups: Vec<Vec<terms::Card>>,
}
