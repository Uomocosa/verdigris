use crate::OPPONENT;
use crate::card_text;
use crate::logic;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChooseAnOpponent;

#[must_use]
pub const fn choose_an_opponent() -> ChooseAnOpponent {
    ChooseAnOpponent
}

#[rustfmt::skip]
impl ChooseAnOpponent {
    #[must_use]
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::Chosen) -> R,
    ) -> logic::Effect {
        card_text::choose(1, logic::Filter::from(OPPONENT)).then(follow_up)
    }
}

impl From<ChooseAnOpponent> for logic::CostOrEffect {
    fn from(_: ChooseAnOpponent) -> Self {
        let filter = logic::Filter::from(OPPONENT);
        let effect: logic::Effect = card_text::choose(1, filter.clone()).into();
        let cost = logic::Cost {
            mana: logic::Mana::default(),
            parts: vec![terms::CostPart::ChooseOpponent { filter }],
        };
        Self::new(effect, cost)
    }
}

impl From<ChooseAnOpponent> for logic::Cost {
    fn from(value: ChooseAnOpponent) -> Self {
        logic::CostOrEffect::from(value).into()
    }
}

impl From<ChooseAnOpponent> for terms::EnteringChoice {
    fn from(_: ChooseAnOpponent) -> Self {
        Self::ChooseOpponent
    }
}
