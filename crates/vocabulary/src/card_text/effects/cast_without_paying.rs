use crate::logic;
use crate::terms;

#[must_use]
pub fn cast_without_paying(subject: impl Into<logic::EffectSubject>) -> logic::CostOrEffect {
    let subject = subject.into();
    let effect = match &subject {
        logic::EffectSubject::Object(
            reference @ (terms::ArgRef::RevealedChosen
            | terms::ArgRef::RevealedNotCast
            | terms::ArgRef::ExiledNotCast
            | terms::ArgRef::LookedRest
            | terms::ArgRef::ExiledByPair),
        ) => logic::Effect::from_kind(terms::EffectKind::CastObjects(*reference)),
        _ => logic::Effect::for_subject(terms::EffectKind::CastWithoutPaying, subject),
    };
    logic::CostOrEffect::new(
        effect,
        logic::Cost {
            mana: logic::Mana::default(),
            parts: Vec::new(),
        },
    )
}
