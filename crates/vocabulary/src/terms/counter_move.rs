use crate::logic;
use crate::terms;

/// 122.5.
///
/// If an effect says to “move” a counter, it means to remove that counter from the object
/// it’s currently on and put it onto a second object. If either of these actions isn’t possible,
/// it’s not possible to move a counter, and no counter is removed from or put onto anything. This
/// may occur if the first and second objects are the same object; if the first object doesn’t have
/// the appropriate kind of counter on it; if the second object can’t have counters put onto it; or
/// if either object is no longer in the correct zone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterMove {
    pub(crate) effect: logic::Effect,
    pub(crate) kind: terms::CounterId,
    pub(crate) amount: terms::Amount,
}

/// 702.58a
///
/// Graft represents both a static ability and a triggered ability. “Graft N” means “This
/// permanent enters with N +1/+1 counters on it” and “Whenever another creature enters, if this
/// permanent has a +1/+1 counter on it, you may move a +1/+1 counter from this permanent onto that
/// creature.”
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterMoveFrom {
    pub(crate) move_: CounterMove,
    pub(crate) from: terms::ArgRef,
}

#[rustfmt::skip]
impl From<CounterMoveFrom> for logic::Effect {
    fn from(move_: CounterMoveFrom) -> Self { move_.into_effect() }
}

#[rustfmt::skip]
impl CounterMove {
    /// 122.5.
    ///
    /// If an effect says to “move” a counter, it means to remove that counter from the object it’s
    /// currently on and put it onto a second object.
    #[must_use]
    pub fn from(self, who: impl Into<terms::ArgRef>) -> terms::CounterMoveFrom {
        terms::CounterMoveFrom::new(self, who.into())
    }
}

impl CounterMoveFrom {
    pub(crate) const fn new(move_: CounterMove, from: terms::ArgRef) -> Self {
        Self { move_, from }
    }

    pub(crate) fn into_effect(self) -> logic::Effect {
        logic::Effect {
            kind: terms::EffectKind::MoveCounters {
                kind: self.move_.kind,
                amount: self.move_.amount,
                from: self.from,
            },
            ..self.move_.effect
        }
    }
}

#[rustfmt::skip]
impl CounterMoveFrom {
    /// 122.5.
    ///
    /// If an effect says to “move” a counter, it means to remove that counter from the object it’s
    /// currently on and put it onto a second object.
    #[must_use]
    pub fn onto(self, who: impl Into<terms::ArgRef>) -> logic::Effect {
        logic::Effect { object: Some(who.into()), ..self.into_effect() }
    }
}
