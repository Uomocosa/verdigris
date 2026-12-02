use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

/// 115.1.
///
/// Some spells and abilities require their controller to choose one or more targets for them. The
/// targets are object(s) and/or player(s) the spell or ability will affect. These targets are
/// declared as part of the process of putting the spell or ability on the stack. The targets can’t
/// be changed except by another spell or ability that explicitly says it can do so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    Event(terms::EventId),
    Result(terms::ResultId),
    Restriction(logic::RestrictionId),
    Definition(terms::DefinitionId),
    Value(terms::RuleId),
}

impl Target {
    #[must_use]
    pub const fn event<E: logic::event::Event>() -> Self {
        Self::Event(E::ID)
    }

    #[must_use]
    pub const fn value<V: ValueRule>() -> Self {
        Self::Value(V::ID)
    }
}
