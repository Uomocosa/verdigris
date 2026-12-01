use crate::terms::Why;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Legality {
    Legal,
    Illegal(Vec<Why>),
}
