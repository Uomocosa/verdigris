use crate::OPPONENT;
use crate::card_text;
use crate::logic;
use crate::terms;

#[must_use]
pub fn choose_an_opponent() -> logic::CostOrEffect {
    let filter = card_text::player() & card_text::controlled_by(OPPONENT);
    let effect: logic::Effect = card_text::choose(1, filter.clone()).into();
    let cost = logic::CostExpr {
        mana: logic::Cost::default(),
        parts: vec![terms::CastCostPart::ChooseOpponent { filter }],
    };
    logic::CostOrEffect::new(effect, cost)
}
