use crate::logic;
use crate::terms;

#[must_use]
pub fn exchange(object: impl Into<terms::ArgRef>, with: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Exchange(with.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: Some(object.into()),
    }
}
