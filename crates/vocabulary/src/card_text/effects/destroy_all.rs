use crate::logic;
use crate::terms;

#[must_use]
pub fn destroy_all(filter: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::DestroyAll(filter.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
