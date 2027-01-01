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
#[definition("120.2a/deal-damage")]
pub fn deal_damage() -> Definition<events::DealDamage> {
    events::DealDamage::happens()
}
