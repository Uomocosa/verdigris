use crate::logic;
use crate::terms;

pub fn become_color(color: terms::Color) -> logic::Lasting {
    logic::Lasting::from(logic::Effect::from_kind(terms::EffectKind::BecomeColor(
        vec![color],
    )))
}
