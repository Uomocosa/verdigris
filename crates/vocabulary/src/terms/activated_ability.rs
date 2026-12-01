use crate::cards::ManaType;
use crate::terms::ActivationCost;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivatedAbility {
    pub cost: ActivationCost,
    pub produces: ManaType,
}
