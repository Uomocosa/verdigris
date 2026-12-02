use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// 122.1.
///
/// A counter is a marker placed on an object or player that modifies its characteristics and/or
/// interacts with a rule, ability, or effect. Counters are not objects and have no characteristics.
/// Notably, a counter is not a token, and a token is not a counter. Counters with the same name or
/// description are interchangeable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct CounterId(pub &'static str);

/// A number of counters of one kind, before the recipient is named.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterTemplate {
    pub(crate) kind: CounterId,
    pub(crate) amount: terms::Amount,
}

#[atomic_delegates]
impl CounterId {
    /// Put this many counters of this kind.
    #[must_use]
    pub fn counters(self, amount: impl Into<terms::Amount>) -> CounterTemplate {}
}

impl CounterTemplate {
    /// Put the counters on the named recipient.
    #[must_use]
    pub fn on(self, who: impl Into<terms::ArgRef>) -> terms::EventTemplate {
        terms::EventTemplate::PutCounters {
            who: who.into(),
            kind: self.kind,
            amount: self.amount,
        }
    }
}
