use crate::logic;
use crate::terms;

#[must_use]
pub fn remove_counters(kind: terms::CounterId, amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::RemoveCounters {
            kind,
            amount: amount.into(),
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
