use crate::THIS;
use crate::YOU;
use crate::card_text;
use crate::logic;
use crate::terms;

#[must_use]
pub fn tap(what: impl Into<terms::TapSubject>) -> logic::CostOrEffect {
    let what = match what.into() {
        terms::TapSubject::Group(group) => {
            return logic::CostOrEffect::effect_only(logic::Effect::for_subject(
                terms::EffectKind::Tap,
                logic::EffectSubject::Group(group),
            ));
        }
        terms::TapSubject::Chosen(what) => what,
    };
    let effect = card_text::choose(what.count.clone(), what.filter.clone()).then(|chosen| {
        logic::Effect::for_subject(
            terms::EffectKind::Tap,
            logic::EffectSubject::Object(chosen.object()),
        )
    });
    if what.fixed_count() == Some(1)
        && what.fixed_minimum() == Some(1)
        && what.filter == logic::Filter::from(THIS)
        && what.total_power.is_none()
    {
        return logic::CostOrEffect::new(
            effect,
            logic::Cost::from(terms::PermanentActivation::Tap),
        );
    }
    if what.fixed_count() == Some(1)
        && what.fixed_minimum() == Some(1)
        && what.total_power.is_none()
        && (what.filter == card_text::another(card_text::creature())
            || what.filter
                == card_text::another(card_text::creature()) & card_text::controlled_by(YOU))
    {
        return logic::CostOrEffect::new(effect, logic::Cost::from(terms::TapOthers::OneOther));
    }
    if let Some(total) = what.total_power {
        return logic::CostOrEffect::new(
            effect,
            logic::Cost::from(terms::TapOthers::TotalPower(total)),
        );
    }
    match (what.fixed_count(), what.fixed_minimum()) {
        (Some(count), Some(minimum)) => logic::CostOrEffect::new(
            effect,
            logic::Cost {
                mana: logic::Mana::default(),
                parts: vec![terms::CostPart::Tap {
                    count,
                    minimum,
                    filter: what.filter,
                }],
            },
        ),
        _ => logic::CostOrEffect::effect_only(effect),
    }
}
