use crate::events;
use crate::terms;

/// A reference to an event argument or to a value derived from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArgRef {
    Arg(terms::ArgId),
    ControllerOf(terms::ArgId),
    OwnerOf(terms::ArgId),
    SourceOf(terms::ArgId),
}

/// The controller of the spell or ability being written.
pub const YOU: terms::ArgRef = events::AbilityContext::SPELL_OR_ABILITY.controller();

#[rustfmt::skip]
impl From<terms::ArgId> for ArgRef {
    fn from(id: terms::ArgId) -> Self { Self::Arg(id) }
}

#[rustfmt::skip]
impl From<terms::This> for ArgRef {
    fn from(_: terms::This) -> Self { Self::SourceOf(events::AbilityContext::SPELL_OR_ABILITY) }
}
