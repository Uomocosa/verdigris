use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;

/// 208.1.
///
/// A creature card has two numbers separated by a slash printed in its lower right corner. The
/// first number is its power (the amount of damage it deals in combat); the second is its toughness
/// (the amount of damage needed to destroy it). For example, 2/3 means the object has power 2 and
/// toughness 3. Power and toughness can be modified or set to particular values by effects.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub struct PowerToughness {
    pub power: i32,
    pub toughness: i32,
}

impl logic::Gets for PowerToughness {
    type Output = logic::Lasting;

    #[atomic_delegate(PowerToughness, Gets)]
    fn kind(self) -> terms::EffectKind {}

    fn build(effect: logic::Effect) -> Self::Output {
        logic::Lasting::from(effect)
    }
}
