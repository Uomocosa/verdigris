use crate::logic;
use crate::terms;

#[must_use]
pub fn copy_card(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::CopyCard, subject.into())
}
