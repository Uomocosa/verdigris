use crate::terms;

#[derive(Debug, Clone, Copy)]
pub struct ReferenceCard {
    pub name: &'static str,
    pub definition: fn() -> terms::CardDefinition,
}
