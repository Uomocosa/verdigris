use crate::logic;
use crate::terms;

#[must_use]
pub fn spell_ability(effect: impl Into<logic::Effect>) -> terms::Modification {
    terms::Modification::from(effect.into())
}
