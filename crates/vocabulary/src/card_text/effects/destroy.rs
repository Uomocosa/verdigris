use crate::logic;
use crate::terms;

#[must_use]
pub fn destroy(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::Destroy, subject.into())
}
