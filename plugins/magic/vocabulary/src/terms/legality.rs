use crate::terms;

/// Whether an action is legal, and why it is not.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Legality {
    Legal,
    Illegal(Vec<terms::Why>),
}
