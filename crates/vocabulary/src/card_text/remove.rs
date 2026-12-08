use crate::card_text;
use crate::logic;
use crate::terms;

#[doc = "A counter removal before its object is named (122.1)."]
#[doc = ""]
#[doc = "122.1. A counter is a marker placed on an object or player that modifies its characteristics"]
#[doc = "and/or interacts with a rule, ability, or effect. Counters are not objects and have no"]
#[doc = "characteristics. Notably, a counter is not a token, and a token is not a counter. Counters with"]
#[doc = "the same name or description are interchangeable."]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterRemoval {
    effect: logic::Effect,
    kind: terms::CounterId,
    amount: terms::Amount,
}

#[doc = "122.1. Counters with the same name or description are interchangeable."]
#[doc = ""]
#[doc = "The object is named by `from`, as in the card text."]
#[must_use]
pub fn remove(amount: terms::CounterAmount) -> CounterRemoval {
    let terms::CounterAmount { count, kind } = amount;
    CounterRemoval {
        effect: card_text::remove_counters(kind, count.clone()),
        kind,
        amount: count,
    }
}

#[doc = "A counter removal that names its object (702.32a)."]
#[doc = ""]
#[doc = "702.32a “Fading N” means “This permanent enters with N fade counters on it” and “At the"]
#[doc = "beginning of your upkeep, remove a fade counter from this permanent. If you can’t, sacrifice"]
#[doc = "the permanent.”"]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CounterRemovalFrom {
    effect: logic::Effect,
    kind: terms::CounterId,
    amount: terms::Amount,
    recipient: terms::ArgRef,
}

#[doc = "122.1. Counters with the same name or description are interchangeable."]
impl From<CounterRemovalFrom> for logic::Effect {
    fn from(removal: CounterRemovalFrom) -> Self {
        removal.effect
    }
}

impl CounterRemoval {
    #[doc = "The object the counter is removed from (702.32a)."]
    #[doc = ""]
    #[doc = "702.32a “At the beginning of your upkeep, remove a fade counter from this permanent. If"]
    #[doc = "you can’t, sacrifice the permanent.”"]
    #[must_use]
    pub fn from(self, who: impl Into<terms::ArgRef>) -> CounterRemovalFrom {
        let recipient = who.into();
        CounterRemovalFrom {
            effect: self.effect.object_from(recipient),
            kind: self.kind,
            amount: self.amount,
            recipient,
        }
    }
}

impl CounterRemovalFrom {
    #[doc = "The consequence when the removal is impossible (101.3)."]
    #[doc = ""]
    #[doc = "101.3. Any part of an instruction that’s impossible to perform is ignored. (In many cases"]
    #[doc = "the card will specify consequences for this; if it doesn’t, there’s no effect.)"]
    #[doc = ""]
    #[doc = "# Notes"]
    #[doc = ""]
    #[doc = "101.3 says “Any part of an instruction that’s impossible to perform is ignored.” A"]
    #[doc = "non-fixed amount falls back to comparing with one counter, so removing more than one counter"]
    #[doc = "can be treated as possible when it is not. A CR-exact model needs an amount-vs-amount"]
    #[doc = "condition atom in `logic::Condition` / `logic::Comparison`; no card uses a non-fixed amount"]
    #[doc = "with `if_you_cant` yet."]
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
