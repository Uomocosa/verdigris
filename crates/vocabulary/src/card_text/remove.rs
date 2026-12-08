use crate::card_text;
use crate::terms;

#[must_use]
pub fn remove(amount: terms::CounterAmount) -> terms::CounterRemoval {
    let terms::CounterAmount { count, kind } = amount;
    terms::CounterRemoval {
        effect: card_text::remove_counters(kind, count.clone()),
        kind,
        amount: count,
    }
}
