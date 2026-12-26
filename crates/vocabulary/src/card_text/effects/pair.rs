use crate::logic;
use crate::terms;

#[must_use]
pub fn pair(object: impl Into<terms::ArgRef>, partner: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect::for_subject(
        terms::EffectKind::Pair {
            partner: partner.into(),
        },
        logic::EffectSubject::from(object.into()),
    )
}
