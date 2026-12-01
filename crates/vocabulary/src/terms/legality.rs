use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Legality {
    Legal,
    Illegal(Vec<terms::Why>),
}
