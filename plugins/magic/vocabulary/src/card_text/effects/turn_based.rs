use crate::logic;
use crate::terms;

#[must_use]
pub fn turn_based(
    moment: impl Into<terms::TriggerEvent>,
    effect: impl Into<logic::Effect>,
) -> terms::Modification {
    terms::Modification::TurnBased(Box::new(terms::TurnBased::new(
        moment.into(),
        effect.into(),
    )))
}
