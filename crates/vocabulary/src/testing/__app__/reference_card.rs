use crate::cards;

#[derive(Debug, Clone, Copy)]
pub struct ReferenceCard {
    pub name: &'static str,
    pub definition: fn() -> cards::CardDefinition,
}
