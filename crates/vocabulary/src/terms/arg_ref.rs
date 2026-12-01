use crate::events;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArgRef {
    Arg(terms::ArgId),
    ControllerOf(terms::ArgId),
    OwnerOf(terms::ArgId),
    SourceOf(terms::ArgId),
}

pub const YOU: terms::ArgRef = events::AbilityContext::SPELL_OR_ABILITY.controller();

#[rustfmt::skip]
impl From<terms::ArgId> for ArgRef {
    fn from(id: terms::ArgId) -> Self { Self::Arg(id) }
}

#[rustfmt::skip]
impl From<terms::This> for ArgRef {
    fn from(_: terms::This) -> Self { Self::SourceOf(events::AbilityContext::SPELL_OR_ABILITY) }
}
