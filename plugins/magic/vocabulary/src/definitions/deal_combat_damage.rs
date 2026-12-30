use crate::prelude::*;

/// Combat Damage
///
/// Damage dealt during the combat damage step by attacking creatures and blocking creatures as a
/// consequence of combat. See rule 510, “Combat Damage Step.”
pub const DEAL_COMBAT_DAMAGE: logic::Definition<events::DealDamage> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("glossary/deal-combat-damage");

fn default() -> logic::Definition {
    logic::Definition::event::<events::DealDamage>()
        & logic::Condition::CausedBy(events::AssignCombatDamage::ID)
}
