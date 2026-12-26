use crate::HAND;
use crate::card_text;
use crate::logic;
use crate::terms;

#[must_use]
pub fn return_to_hand(what: impl Into<terms::Selection>) -> logic::CostOrEffect {
    let what = what.into();
    let cost = match (what.fixed_count(), what.fixed_minimum()) {
        (Some(count), Some(minimum)) if minimum == count => logic::CostExpr {
            mana: logic::Cost::default(),
            parts: vec![terms::CastCostPart::ReturnToHand {
                count,
                filter: what.filter.clone(),
            }],
        },
        _ => logic::CostExpr::unpayable(),
    };
    let effect = card_text::choose(what.count.clone(), what.filter)
        .then(|chosen| card_text::put(chosen.object()).into(HAND.of(terms::arg_ref::OWNER)));
    logic::CostOrEffect::new(effect, cost)
}
