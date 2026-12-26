use crate::logic;
use crate::terms;

#[must_use]
pub fn double_power(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    let mut effect = logic::Effect::for_subject(terms::EffectKind::DoublePower, subject.into());
    effect.duration = terms::Duration::UntilEndOfTurn;
    effect
}
