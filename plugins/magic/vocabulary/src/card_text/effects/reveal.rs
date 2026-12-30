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
            if subject.is_this() {
                let effect = logic::Effect::for_subject(terms::EffectKind::Nothing, subject);
                logic::CostOrEffect::new(effect, logic::Cost::from(terms::SelfCost::Reveal))
            } else {
                let kind = match &subject {
                    logic::EffectSubject::Object(reference) => {
                        terms::EffectKind::Reveal(*reference)
                    }
                    logic::EffectSubject::Target(_) | logic::EffectSubject::Group(_) => {
                        terms::EffectKind::Nothing
                    }
                };
                logic::CostOrEffect::effect_only(logic::Effect::for_subject(kind, subject))
            }
        }
    }
}
