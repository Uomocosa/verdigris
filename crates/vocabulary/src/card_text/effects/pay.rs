use crate::logic;
use crate::terms;

#[must_use]
pub fn pay(cost: impl Into<terms::ScaledCost>) -> logic::CostOrEffect {
    let cost = cost.into();
    let mana = match cost.times {
        terms::Amount::Fixed(times) => (0..times).fold(logic::Cost::default(), |total, _| {
            total.increased_by(cost.cost)
        }),
        _ => {
            return logic::CostOrEffect::effect_only(logic::Effect::from_kind(
                terms::EffectKind::Pay(cost),
            ));
        }
    };
    logic::CostOrEffect::new(
        logic::Effect::from_kind(terms::EffectKind::Pay(cost)),
        logic::CostExpr {
            mana,
            parts: Vec::new(),
        },
    )
}
