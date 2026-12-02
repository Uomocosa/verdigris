use crate::events;
use crate::logic;

#[must_use]
pub const fn casting() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Cast>(events::Cast::SPELL, events::Cast::CASTER)
}

#[must_use]
pub const fn assign_combat_damage() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::AssignCombatDamage>(
        events::AssignCombatDamage::SOURCE,
        events::AssignCombatDamage::TARGET,
    )
}

#[must_use]
pub const fn assigning_combat_damage() -> logic::AssignedDamageAmount {
    logic::AssignedDamageAmount
}
