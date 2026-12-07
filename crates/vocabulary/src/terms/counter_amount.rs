use crate::card_text;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;

/// 122.1.
///
/// A counter is a marker placed on an object or player that modifies its characteristics and/or
/// interacts with a rule, ability, or effect. Counters are not objects and have no characteristics.
/// Notably, a counter is not a token, and a token is not a counter. Counters with the same name or
/// description are interchangeable.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterAmount {
    pub count: terms::Amount,
    pub kind: terms::CounterId,
}

#[rustfmt::skip]
impl CounterAmount {
    /// Put the counters on the named recipient.
    #[must_use]
    pub fn on(self, who: impl Into<terms::ArgRef>) -> logic::Effect {
        card_text::put_counters(self.kind, self.count).object_from(who)
    }

    /// Remove the counters from the named recipient.
    #[must_use]
    pub fn removed_from(self, who: impl Into<terms::ArgRef>) -> logic::Effect {
        card_text::remove_counters(self.kind, self.count).object_from(who)
    }
}

impl logic::Gets for CounterAmount {
    type Output = logic::Effect;

    #[atomic_delegate(CounterAmount, Gets)]
    fn kind(self) -> terms::EffectKind {}

    fn build(effect: logic::Effect) -> Self::Output {
        effect
    }
}

impl std::ops::Mul<terms::CounterId> for u32 {
    type Output = terms::CounterAmount;

    fn mul(self, kind: terms::CounterId) -> terms::CounterAmount {
        terms::CounterAmount {
            count: self.into(),
            kind,
        }
    }
}

impl std::ops::Mul<terms::CounterId> for terms::Amount {
    type Output = terms::CounterAmount;

    fn mul(self, kind: terms::CounterId) -> terms::CounterAmount {
        terms::CounterAmount { count: self, kind }
    }
}

impl std::ops::Mul<terms::CounterId> for terms::KeywordAmount {
    type Output = terms::CounterAmount;

    fn mul(self, kind: terms::CounterId) -> terms::CounterAmount {
        terms::CounterAmount {
            count: self.into(),
            kind,
        }
    }
}

impl std::ops::Mul<terms::CounterId> for &terms::KeywordAmount {
    type Output = terms::CounterAmount;

    fn mul(self, kind: terms::CounterId) -> terms::CounterAmount {
        terms::CounterAmount {
            count: (*self).into(),
            kind,
        }
    }
}
