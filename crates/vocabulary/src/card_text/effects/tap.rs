use crate::card_text;
use crate::logic;
use crate::terms;

#[must_use]
pub fn tap(what: impl Into<terms::Selection>) -> logic::CostOrEffect {
    let what = what.into();
    let cost = match (what.fixed_count(), what.fixed_minimum()) {
        (Some(count), Some(minimum)) => logic::CostExpr {
            mana: logic::Cost::default(),
            parts: vec![terms::CastCostPart::Tap {
                count,
                minimum,
                filter: what.filter.clone(),
            }],
        },
        _ => logic::CostExpr::unpayable(),
    };
    let effect = card_text::choose(what.count.clone(), what.filter).then(|chosen| {
        logic::Effect::for_subject(
            terms::EffectKind::Tap,
            logic::EffectSubject::Object(chosen.object()),
        )
    });
    logic::CostOrEffect::new(effect, cost)
}
