use crate::logic;

/// The reason an action is illegal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Why {
    Restriction(logic::RestrictionId),
    NotMatching,
    NotPerformable,
    NotYours,
    NotAttacking,
    BlocksMoreThanOne,
    Required,
    WrongTiming,
}
