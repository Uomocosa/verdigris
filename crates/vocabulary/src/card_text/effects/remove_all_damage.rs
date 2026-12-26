use crate::logic;
use crate::terms;

#[must_use]
pub fn remove_all_damage(subject: impl Into<logic::EffectSubject>) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::RemoveAllDamage, subject.into())
}
