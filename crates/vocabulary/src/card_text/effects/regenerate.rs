use crate::logic;
use crate::terms;

#[must_use]
pub fn regenerate(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    let mut effect = logic::Effect::for_subject(terms::EffectKind::Regenerate, subject.into());
    effect.duration = terms::Duration::UntilEndOfTurn;
    effect
}
