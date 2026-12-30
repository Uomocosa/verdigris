use crate::card_text::{at_least, counters};
use crate::logic;
use crate::terms;

/// 122.1.
///
/// A counter is a marker placed on an object or player that modifies its characteristics and/or
/// interacts with a rule, ability, or effect. Counters are not objects and have no characteristics.
/// Notably, a counter is not a token, and a token is not a counter. Counters with the same name or
/// description are interchangeable.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterRemoval {
    pub(crate) effect: logic::Effect,
    pub(crate) kind: terms::CounterId,
    pub(crate) amount: terms::Amount,
}

/// 702.32a
///
/// Fading is a keyword that represents two abilities. “Fading N” means “This permanent enters
/// with N fade counters on it” and “At the beginning of your upkeep, remove a fade counter from
/// this permanent. If you can’t, sacrifice the permanent.”
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterRemovalFrom {
    pub(crate) removal: CounterRemoval,
    pub(crate) recipient: terms::ArgRef,
}

#[rustfmt::skip]
impl From<CounterRemovalFrom> for logic::Effect {
    fn from(removal: CounterRemovalFrom) -> Self { removal.effect() }
}

impl CounterRemoval {
    pub(crate) fn threshold(&self) -> i32 {
        match &self.amount {
            terms::Amount::Fixed(amount) => i32::try_from(*amount).unwrap_or(i32::MAX),
            _ => 1,
        }
    }
}

#[rustfmt::skip]
impl CounterRemoval {
    /// 702.32a
    ///
    /// Fading is a keyword that represents two abilities. “Fading N” means “This permanent enters
    /// with N fade counters on it” and “At the beginning of your upkeep, remove a fade counter from
    /// this permanent. If you can’t, sacrifice the permanent.”
    #[must_use]
    pub fn from(self, who: impl Into<terms::ArgRef>) -> terms::CounterRemovalFrom {
        terms::CounterRemovalFrom::new(self, who.into())
    }
}

impl CounterRemovalFrom {
    pub(crate) const fn new(removal: CounterRemoval, recipient: terms::ArgRef) -> Self {
        Self { removal, recipient }
    }
}

#[rustfmt::skip]
impl CounterRemovalFrom {
    pub(crate) fn effect(&self) -> logic::Effect { self.removal.effect.clone().object_from(self.recipient) }
    pub(crate) fn has_enough(&self) -> logic::Condition { counters(self.removal.kind).of(self.recipient).is(at_least(self.removal.threshold())) }

    /// 101.3.
    ///
    /// Any part of an instruction that’s impossible to perform is ignored. (In many cases the card
    /// will specify consequences for this; if it doesn’t, there’s no effect.)
    ///
    /// # Notes
    ///
    /// 101.3 says “Any part of an instruction that’s impossible to perform is ignored.” A non-fixed
    /// amount falls back to comparing with one counter, so removing more than one counter can be
    /// treated as possible when it is not. A CR-exact model needs an amount-vs-amount condition
    /// atom in `logic::Condition` / `logic::Comparison`; no card uses a non-fixed amount here.
    #[must_use]
    pub fn if_you_cant(self, otherwise: impl Into<logic::Effect>) -> logic::Effect {
        self.effect().if_(self.has_enough()).otherwise(otherwise)
    }
}
