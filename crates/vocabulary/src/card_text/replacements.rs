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
pub const fn recipient() -> terms::ArgId {
    events::DealDamage::RECIPIENT
}

#[must_use]
pub const fn spell_or_ability() -> terms::ArgId {
    events::BecomeTarget::SPELL_OR_ABILITY
}

#[must_use]
pub const fn its_controller() -> terms::ArgRef {
    events::DealDamage::SOURCE.controller()
}

#[must_use]
pub const fn tap() -> logic::EventVerb {
    logic::EventVerb::of::<events::Tap>()
}
