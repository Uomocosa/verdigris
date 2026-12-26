use crate::logic;
use crate::terms;

#[must_use]
pub const fn additional_phase(phase: logic::Phase) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::AdditionalPhase(phase),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
