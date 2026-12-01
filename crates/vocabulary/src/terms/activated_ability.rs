use crate::logic;
use crate::terms;

/// 602.1.
///
/// Activated abilities have a cost and an effect. They are written as “[Cost]: [Effect.]
/// [Activation instructions (if any).]”
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivatedAbility {
    pub cost: terms::ActivationCost,
    pub produces: logic::ManaType,
}
