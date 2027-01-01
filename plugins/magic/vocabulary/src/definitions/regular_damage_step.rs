use crate::prelude::*;

/// 510.4.
///
/// The only creatures that assign combat damage in that step are the remaining attackers
/// and blockers that had neither first strike nor double strike as the first combat damage step
/// began, as well as the remaining attackers and blockers that currently have double strike.
#[definition("510.4/regular-damage-step")]
pub fn regular_damage_step() -> Definition<events::JoinCombatDamageStep> {
    events::JoinCombatDamageStep::happens() & !logic::Condition::True
}
