use crate::logic;
use crate::terms;

#[must_use]
pub fn phase_in(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::PhaseIn, subject.into())
}
