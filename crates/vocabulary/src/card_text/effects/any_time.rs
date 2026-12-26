use crate::logic;
use crate::terms;

#[must_use]
pub fn any_time(
    condition: impl Into<logic::Condition>,
    effect: impl Into<logic::Effect>,
) -> terms::Modification {
    terms::Modification::AnyTime(Box::new(terms::AnyTime::new(
        condition.into(),
        effect.into(),
    )))
}
