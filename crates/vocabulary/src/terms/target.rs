use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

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

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic::event::Event;
    use crate::logic::value_rule::ValueRule;
    use crate::terms;

    #[test]
    fn test_usage() {
        let event = terms::Target::event::<events::Draw>();
        assert!(matches!(event, terms::Target::Event(id) if id == events::Draw::ID));
        let value = terms::Target::value::<terms::MaximumHandSize>();
        assert!(matches!(value, terms::Target::Value(id) if id == terms::MaximumHandSize::ID));
    }
}
