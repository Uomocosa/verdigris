use crate::logic;

#[derive(Debug, Clone, Copy)]
pub struct ReferenceCard {
    pub name: &'static str,
    pub definition: fn() -> logic::CardDefinition,
}
