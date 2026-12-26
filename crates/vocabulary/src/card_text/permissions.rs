use crate::events;
use crate::logic;

#[must_use]
pub const fn casting() -> logic::CantRestriction<events::Cast> {
    logic::CantRestriction::<events::Cast>::from_roles(events::Cast::SPELL, events::Cast::CASTER)
}

#[must_use]
pub const fn assign_combat_damage() -> logic::CantRestriction<events::AssignCombatDamage> {
    logic::CantRestriction::<events::AssignCombatDamage>::from_roles(
        events::AssignCombatDamage::SOURCE,
        events::AssignCombatDamage::TARGET,
    )
    .citing(events::assign_combat_damage::NOT_A_BLOCKER)
}

#[must_use]
pub const fn assigning_combat_damage() -> logic::AssignedDamageAmount {
    logic::AssignedDamageAmount
}
