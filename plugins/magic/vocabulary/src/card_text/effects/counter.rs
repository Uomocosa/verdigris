use crate::logic;
use crate::terms;

#[must_use]
pub fn counter(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::Counter, subject.into())
}
