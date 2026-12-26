use crate::logic;
use crate::terms;

#[must_use]
pub const fn open_attraction() -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::OpenAttraction)
}
