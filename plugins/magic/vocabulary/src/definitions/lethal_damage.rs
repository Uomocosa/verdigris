use crate::prelude::*;

/// Lethal Damage
///
/// An amount of damage greater than or equal to a creature’s toughness. See rules 120.4a, 120.6,
/// 510.1, and 704.5g.
#[definition("glossary/lethal-damage")]
pub fn lethal_damage() -> Definition<events::AssignCombatDamage> {
    let amount_at_least_remaining_toughness =
        logic::Condition::ArgAtLeastRemainingToughness(events::AssignCombatDamage::AMOUNT)
            .of(events::AssignCombatDamage::TARGET);
    events::AssignCombatDamage::happens() & amount_at_least_remaining_toughness
}
