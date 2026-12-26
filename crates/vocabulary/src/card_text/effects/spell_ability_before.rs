use crate::logic;
use crate::terms;

#[must_use]
pub fn spell_ability_before(effect: impl Into<logic::Effect>) -> terms::Modification {
    terms::Modification::SpellBefore(Box::new(effect.into()))
}
