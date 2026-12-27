use crate::OPPONENT;
use crate::card_text;
use crate::logic;
use crate::terms;

#[must_use]
pub fn choose_an_opponent() -> logic::CostOrEffect {
    let filter = logic::Filter::from(OPPONENT);
    let effect: logic::Effect = card_text::choose(1, filter.clone()).into();
    let cost = logic::Cost {
        mana: logic::Mana::default(),
        parts: vec![terms::CostPart::ChooseOpponent { filter }],
    };
    logic::CostOrEffect::new(effect, cost)
}
