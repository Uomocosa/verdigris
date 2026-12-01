use crate::logic;
use crate::terms;

/// 122.1.
///
/// A counter is a marker placed on an object or player that modifies its characteristics and/or
/// interacts with a rule, ability, or effect. Counters are not objects and have no characteristics.
/// Notably, a counter is not a token, and a token is not a counter. Counters with the same name or
/// description are interchangeable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CounterAmount {
    pub count: u32,
    pub kind: terms::CounterId,
}

#[rustfmt::skip]
impl logic::Gets for CounterAmount {
    fn kind(self) -> terms::EffectKind { terms::EffectKind::Poison(self) }
}

impl std::ops::Mul<terms::CounterId> for u32 {
    type Output = terms::CounterAmount;

    fn mul(self, kind: terms::CounterId) -> terms::CounterAmount {
        terms::CounterAmount { count: self, kind }
    }
}
