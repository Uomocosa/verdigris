use crate::logic::RestrictionId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Why {
    Restriction(RestrictionId),
    NotMatching,
    NotPerformable,
    NotYours,
    NotAttacking,
    BlocksMoreThanOne,
    Required,
    WrongTiming,
}
