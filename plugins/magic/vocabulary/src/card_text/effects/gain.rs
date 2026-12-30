use crate::logic;

pub fn gain(ability: impl Into<logic::Ability>) -> logic::Lasting {
    logic::Lasting::from(logic::Effect::from_kind(ability.into().gain_kind()))
}
