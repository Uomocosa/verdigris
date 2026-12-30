use crate::logic;
use crate::terms;

#[must_use]
pub fn convert(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::Convert, subject.into())
}
