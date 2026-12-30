use crate::logic;
use crate::terms;

#[must_use]
pub fn put_counters_effect(amount: terms::CounterAmount) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::PutCounters {
            kind: amount.kind,
            amount: amount.count,
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
