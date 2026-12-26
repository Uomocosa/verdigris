use crate::logic;
use crate::terms;

#[must_use]
pub fn cast_without_paying(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::CastWithoutPaying, subject.into())
}
