use crate::events;
use crate::logic;
use crate::terms;

/// 510.4.
///
/// If at least one attacking or blocking creature has first strike (see rule 702.7) or
/// double strike (see rule 702.4) as the combat damage step begins, the only creatures that assign
/// combat damage in that step are those with first strike or double strike.
pub const FIRST_STRIKE_DAMAGE_STEP: logic::Definition<events::JoinCombatDamageStep> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("510.4/first-strike-damage-step");

fn default() -> logic::Definition {
    logic::Definition::event::<events::JoinCombatDamageStep>() & !logic::Condition::True
}
