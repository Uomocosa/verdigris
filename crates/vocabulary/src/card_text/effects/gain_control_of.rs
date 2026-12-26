use crate::logic;
use crate::terms;

pub fn gain_control_of(target: impl Into<logic::Target>) -> logic::Lasting {
    logic::Lasting::from(logic::Effect::from_kind(terms::EffectKind::GainControl).to(target))
}
