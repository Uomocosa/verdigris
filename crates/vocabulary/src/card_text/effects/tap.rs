use crate::card_text;
use crate::logic;
use crate::terms;

#[must_use]
pub fn tap(what: impl Into<terms::Selection>) -> logic::CostOrEffect {
    let what = what.into();
    if what.fixed_count() == Some(1)
        && what.fixed_minimum() == Some(1)
        && what.filter == logic::Filter::source()
        && what.total_power.is_none()
    {
        let effect = card_text::choose(what.count.clone(), what.filter).then(|chosen| {
            logic::Effect::for_subject(
                terms::EffectKind::Tap,
                logic::EffectSubject::Object(chosen.object()),
            )
        });
        let mut action = logic::CostOrEffect::new(effect, logic::CostExpr::default());
        action.permanent = Some(terms::PermanentActivation::Tap);
        return action;
    }
    let tap_others = match what.total_power {
        Some(total) => Some(terms::TapOthers::TotalPower(total)),
        None if what.fixed_count() == Some(1)
            && what.fixed_minimum() == Some(1)
            && what.filter == card_text::another_creature() =>
        {
            Some(terms::TapOthers::OneOther)
        }
        None => None,
    };
    let cost = if what.total_power.is_some() {
        logic::CostExpr::unpayable()
    } else {
        match (what.fixed_count(), what.fixed_minimum()) {
            (Some(count), Some(minimum)) => logic::CostExpr {
                mana: logic::Cost::default(),
                parts: vec![terms::CastCostPart::Tap {
                    count,
                    minimum,
                    filter: what.filter.clone(),
                }],
            },
            _ => logic::CostExpr::unpayable(),
        }
    };
    let effect = card_text::choose(what.count.clone(), what.filter).then(|chosen| {
        logic::Effect::for_subject(
            terms::EffectKind::Tap,
            logic::EffectSubject::Object(chosen.object()),
        )
    });
    let mut action = logic::CostOrEffect::new(effect, cost);
    action.tap_others = tap_others;
    action
}
