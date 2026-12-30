use crate::logic;
use crate::terms;

#[must_use]
pub fn pay(cost: impl Into<terms::ScaledCost>) -> logic::CostOrEffect {
    let cost = cost.into();
    let effect = logic::Effect::from_kind(terms::EffectKind::Pay(cost.clone()));
    let mana = match cost.times {
        terms::Amount::Fixed(times) => (0..times).fold(logic::Mana::default(), |total, _| {
            total.increased_by(cost.cost)
        }),
        _ => return logic::CostOrEffect::effect_only(effect),
    };
    logic::CostOrEffect::new(
        effect,
        logic::Cost {
            mana,
            parts: Vec::new(),
        },
    )
}
