use crate::EXILE;
use crate::STACK;
use crate::THIS;
use crate::card_text::{exile, if_, leave, put_into};
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub const fn deals_damage() -> logic::DamageHook {
    logic::DamageHook(logic::Condition::True)
}

#[must_use]
pub const fn damage_amount() -> terms::Amount {
    terms::Amount::FromArg(events::DealDamage::AMOUNT)
}

#[must_use]
pub const fn all_damage() -> terms::Amount {
    damage_amount()
}

#[must_use]
pub fn prevent(amount: impl Into<terms::Amount>) -> logic::PreventDamage {
    logic::PreventDamage::new(amount)
}

#[must_use]
pub const fn recipient() -> terms::ArgId {
    events::DealDamage::RECIPIENT
}

#[must_use]
pub const fn spell_or_ability() -> terms::ArgId {
    events::BecomeTarget::TARGETED_BY
}

#[must_use]
pub const fn its_controller() -> terms::ArgRef {
    events::DealDamage::SOURCE.controller()
}

#[must_use]
pub const fn tap() -> logic::EventVerb {
    logic::EventVerb::of::<events::Tap>()
}

#[must_use]
pub fn exile_instead_of_putting_it_anywhere_else(when: logic::Condition) -> terms::Modification {
    if_(THIS).would(leave(STACK) & !put_into(EXILE)).when(when).instead(exile(THIS)).modification
}
