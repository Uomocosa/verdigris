use crate::logic;
use crate::terms;

#[must_use]
pub fn turn_face_down(
    subject: impl Into<logic::EffectSubject>,
    listed: terms::FaceDownCharacteristics,
) -> logic::Effect {
    logic::Effect::for_subject(terms::EffectKind::TurnFaceDown(listed), subject.into())
}
