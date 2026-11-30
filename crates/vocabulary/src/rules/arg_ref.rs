use crate::events;
use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArgRef {
    Arg(rules::ArgId),
    ControllerOf(rules::ArgId),
    OwnerOf(rules::ArgId),
    SourceOf(rules::ArgId),
}

pub const YOU: rules::ArgRef = events::AbilityContext::SPELL_OR_ABILITY.controller();

#[rustfmt::skip]
impl From<rules::ArgId> for ArgRef {
    fn from(id: rules::ArgId) -> Self { Self::Arg(id) }
}

#[rustfmt::skip]
impl From<rules::This> for ArgRef {
    fn from(_: rules::This) -> Self { Self::SourceOf(events::AbilityContext::SPELL_OR_ABILITY) }
}
