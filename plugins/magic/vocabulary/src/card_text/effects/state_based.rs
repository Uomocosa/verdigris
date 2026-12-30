use crate::logic;
use crate::terms;

#[must_use]
pub fn state_based(
    condition: impl Into<logic::Condition>,
    effect: impl Into<logic::Effect>,
) -> terms::Modification {
    terms::Modification::StateBased(Box::new(terms::StateBased::new(
        condition.into(),
        effect.into(),
    )))
}
