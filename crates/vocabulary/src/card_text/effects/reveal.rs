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
            let mut action = logic::CostOrEffect::new(
                logic::Effect::for_subject(terms::EffectKind::Nothing, subject.clone()),
                logic::CostExpr::default(),
            );
            if subject.is_this() {
                action.self_cost = Some(terms::SelfCost::Reveal);
            }
            action
        }
    }
}
