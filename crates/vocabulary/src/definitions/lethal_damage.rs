use crate::events;
use crate::logic;
use crate::terms;

/// Lethal Damage
///
/// An amount of damage greater than or equal to a creature’s toughness. See rules 120.4a, 120.6,
/// 510.1, and 704.5g.
pub const LETHAL_DAMAGE: logic::Definition<events::AssignCombatDamage> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("glossary/lethal-damage");

fn default() -> logic::Definition {
    logic::Definition::event::<events::AssignCombatDamage>()
        & logic::Condition::ArgAtLeastRemainingToughness(events::AssignCombatDamage::AMOUNT)
            .of(events::AssignCombatDamage::TARGET)
}
