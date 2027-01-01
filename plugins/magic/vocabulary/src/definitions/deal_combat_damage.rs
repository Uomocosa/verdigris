use crate::prelude::*;

/// Combat Damage
///
/// Damage dealt during the combat damage step by attacking creatures and blocking creatures as a
/// consequence of combat. See rule 510, “Combat Damage Step.”
#[definition("glossary/deal-combat-damage")]
pub fn deal_combat_damage() -> Definition<events::DealDamage> {
    events::DealDamage::happens() & logic::Condition::CausedBy(events::AssignCombatDamage::ID)
}
