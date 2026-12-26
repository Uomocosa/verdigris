use crate::logic;
use crate::terms;

#[must_use]
pub fn attach(object: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Attach,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: Some(object.into()),
    }
}
