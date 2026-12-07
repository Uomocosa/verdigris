use crate::events;
use crate::logic;
use crate::terms;

/// 510.4.
///
/// The only creatures that assign combat damage in that step are the remaining attackers
/// and blockers that had neither first strike nor double strike as the first combat damage step
/// began, as well as the remaining attackers and blockers that currently have double strike.
pub const REGULAR_DAMAGE_STEP: logic::Definition<events::JoinCombatDamageStep> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("510.4/regular-damage-step");

fn default() -> logic::Definition {
    logic::Definition::event::<events::JoinCombatDamageStep>() & !logic::Condition::True
}
