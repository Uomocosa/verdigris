use crate::logic;
use crate::terms;

#[must_use]
pub fn sacrifice(what: impl Into<terms::Sacrificed>) -> logic::CostOrEffect {
    let what = what.into();
    let effect = logic::Effect::from(what.clone());
    match &what {
        terms::Sacrificed::These(subject) if subject.is_this() => {
            logic::CostOrEffect::new(effect, logic::Cost::from(terms::SelfCost::Sacrifice))
        }
        terms::Sacrificed::Chosen(selection) => match selection.fixed_count() {
            Some(count) => logic::CostOrEffect::new(
                effect,
                logic::Cost {
                    mana: logic::Mana::default(),
                    parts: vec![terms::CostPart::Sacrifice {
                        count,
                        filter: selection.filter.clone(),
                    }],
                },
            ),
            None => logic::CostOrEffect::effect_only(effect),
        },
        terms::Sacrificed::These(_) => logic::CostOrEffect::effect_only(effect),
        terms::Sacrificed::Entering(cards) => {
            let mut action = logic::CostOrEffect::effect_only(effect);
            action.entering_sacrifice = Some(cards.clone());
            action
        }
    }
}
