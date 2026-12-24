use crate::card_text;
use crate::logic;
use crate::terms;

/// The builder `put_counters(n * KIND)` returns: it says where the counters go. `.on(object)`
/// puts them on an object, `.to(target)` on a target (115.1d).
///
/// Counters on an entering object are `enters_with`, not this.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterPut {
    pub(crate) amount: terms::CounterAmount,
}

#[rustfmt::skip]
impl CounterPut {
    /// Put the counters on the named object (122.6).
    #[must_use]
    pub fn on(self, who: impl Into<terms::ArgRef>) -> logic::Effect {
        card_text::effects::put_counters_effect(self.amount).object_from(who)
    }

    /// Put the counters on the named target (115.1d).
    #[must_use]
    pub fn to(self, target: impl Into<logic::Target>) -> logic::Effect {
        card_text::effects::put_counters_effect(self.amount).to(target)
    }
}
