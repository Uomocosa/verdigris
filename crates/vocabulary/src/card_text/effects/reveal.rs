use crate::logic;
use crate::terms;

#[must_use]
pub fn reveal(what: impl Into<terms::RevealTarget>) -> logic::CostOrEffect {
    match what.into() {
        terms::RevealTarget::Entering(cards) => {
            let mut action = logic::CostOrEffect::effect_only(logic::Effect::from_kind(
                terms::EffectKind::Nothing,
            ));
            action.entering_reveal = Some(cards);
            action
        }
        terms::RevealTarget::Object(subject) => {
            let effect = logic::Effect::for_subject(terms::EffectKind::Nothing, subject.clone());
            if subject.is_this() {
                logic::CostOrEffect::new(effect, logic::Cost::from(terms::SelfCost::Reveal))
            } else {
                logic::CostOrEffect::effect_only(effect)
            }
        }
    }
}
