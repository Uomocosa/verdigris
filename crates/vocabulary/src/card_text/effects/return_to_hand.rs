use crate::HAND;
use crate::card_text;
use crate::logic;
use crate::terms;

#[must_use]
pub fn return_to_hand(what: impl Into<terms::Selection>) -> logic::CostOrEffect {
    let what = what.into();
    let effect = card_text::choose(what.count.clone(), what.filter.clone())
        .then(|chosen| card_text::put(chosen.object()).into(HAND.of(terms::arg_ref::OWNER)));
    match (what.fixed_count(), what.fixed_minimum()) {
        (Some(count), Some(minimum)) if minimum == count => logic::CostOrEffect::new(
            effect,
            logic::Cost {
                mana: logic::Mana::default(),
                parts: vec![terms::CostPart::ReturnToHand {
                    count,
                    filter: what.filter,
                }],
            },
        ),
        _ => logic::CostOrEffect::effect_only(effect),
    }
}
