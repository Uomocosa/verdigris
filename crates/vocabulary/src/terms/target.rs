use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

/// 115.1.
///
/// Some spells and abilities require their controller to choose one or more targets for them. The
/// targets are object(s) and/or player(s) the spell or ability will affect. These targets are
/// declared as part of the process of putting the spell or ability on the stack. The targets can’t
/// be changed except by another spell or ability that explicitly says it can do so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Target {
    Event(terms::EventId),
    Result(terms::ResultId),
    Restriction(logic::RestrictionId),
    Definition(terms::DefinitionId),
    Value(terms::RuleId),
    CostPattern(terms::CostPattern),
}

impl Target {
    #[must_use]
    pub const fn event<E: logic::event::Event>() -> Self {
        Self::Event(E::ID)
    }

    /// Whether this target answers a lookup for `other`: a cost pattern covers each
    /// event in it, a plain event covers only itself, anything else covers only itself.
    /// An origin-zone condition is not part of covering; the lookup with the spell in
    /// hand evaluates it (601.2a).
    #[must_use]
    pub fn covers(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::CostPattern(pattern), Self::Event(id)) => pattern.events.covers(*id),
            _ => self == other,
        }
    }

    #[must_use]
    pub const fn value<V: ValueRule>() -> Self {
        Self::Value(V::ID)
    }
}
