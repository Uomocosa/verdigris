use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterRemoval {
    effect: logic::Effect,
    kind: terms::CounterId,
    amount: terms::Amount,
    recipient: terms::ArgRef,
}

#[must_use]
pub fn remove(amount: terms::CounterAmount) -> CounterRemoval {
    let terms::CounterAmount { count, kind } = amount;
    CounterRemoval {
        effect: card_text::remove_counters(kind, count.clone()),
        kind,
        amount: count,
        recipient: THIS.into(),
    }
}

impl From<CounterRemoval> for logic::Effect {
    fn from(removal: CounterRemoval) -> Self {
        removal.effect
    }
}

impl CounterRemoval {
    #[must_use]
    pub fn from(mut self, who: impl Into<terms::ArgRef>) -> Self {
        self.recipient = who.into();
        self.effect = self.effect.object_from(self.recipient);
        self
    }

    #[must_use]
    pub fn if_you_cant(self, otherwise: impl Into<logic::Effect>) -> logic::Effect {
        let threshold = match &self.amount {
            terms::Amount::Fixed(amount) => i32::try_from(*amount).unwrap_or(i32::MAX),
            _ => 1,
        };
        let enough =
            card_text::counters(self.kind).of(self.recipient).is(card_text::at_least(threshold));
        self.effect.if_(enough).otherwise(otherwise)
    }
}
