use crate::card_text;
use crate::creature;
use crate::effects;
use crate::rules;
use crate::terms;

#[must_use]
pub fn all(filter: impl Into<effects::Filter>) -> terms::All {
    terms::All(filter.into())
}

#[must_use]
pub fn you() -> terms::All {
    card_text::all(effects::Filter::player() & effects::Filter::controlled_by(rules::Players::You))
}

#[must_use]
pub fn each_opponent() -> terms::All {
    card_text::all(
        effects::Filter::player() & effects::Filter::controlled_by(rules::Players::Opponents),
    )
}

#[must_use]
pub fn this() -> terms::All {
    card_text::all(creature() & effects::Filter::source())
}

#[must_use]
pub fn enchanted() -> terms::All {
    card_text::all(creature() & effects::Filter::enchanted())
}

#[must_use]
pub const fn enters_tapped() -> terms::Replacement {
    terms::Replacement::EntersTapped
}

#[must_use]
pub const fn enters_with(amount: terms::CounterAmount) -> terms::Replacement {
    terms::Replacement::EntersWithCounters(amount)
}

#[must_use]
pub fn if_a(filter: impl Into<effects::Filter>) -> terms::If {
    terms::If(all(filter.into()))
}

#[must_use]
pub fn if_you() -> terms::If {
    terms::If(you())
}

#[must_use]
pub fn if_a_player() -> terms::If {
    terms::If(all(effects::Filter::player()))
}

#[must_use]
pub fn if_an_opponent() -> terms::If {
    terms::If(each_opponent())
}
