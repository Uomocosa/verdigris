use crate::prelude::*;

/// 120.2a.
///
/// Damage may be dealt as a result of combat. Each attacking and blocking creature deals combat
/// damage equal to its power during the combat damage step.
///
/// 120.2b.
///
/// Damage may be dealt as an effect of a spell or ability. The spell or ability will specify which
/// object deals that damage.
pub const DEAL_DAMAGE: logic::Definition<events::DealDamage> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("120.2a/deal-damage");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::DealDamage>()
}
