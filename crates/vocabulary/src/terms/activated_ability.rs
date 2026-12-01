use crate::logic;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivatedAbility {
    pub cost: terms::ActivationCost,
    pub produces: logic::ManaType,
}
