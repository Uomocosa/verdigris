use crate::logic;
use crate::terms;

#[must_use]
pub fn linked(
    object: impl Into<terms::ArgRef>,
    to: impl Into<terms::ArgRef>,
    designation: terms::Designation,
) -> logic::Effect {
    logic::Effect::for_subject(
        terms::EffectKind::LinkObjects {
            to: to.into(),
            designation,
        },
        logic::EffectSubject::from(object.into()),
    )
}
