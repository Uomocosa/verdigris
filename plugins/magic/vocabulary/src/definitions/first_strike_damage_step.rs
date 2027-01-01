use crate::prelude::*;

/// 510.4.
///
/// If at least one attacking or blocking creature has first strike (see rule 702.7) or
/// double strike (see rule 702.4) as the combat damage step begins, the only creatures that assign
/// combat damage in that step are those with first strike or double strike.
#[definition("510.4/first-strike-damage-step")]
pub fn first_strike_damage_step() -> Definition<events::JoinCombatDamageStep> {
    events::JoinCombatDamageStep::happens() & !logic::Condition::True
}
