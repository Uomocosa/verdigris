use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;

/// A power/toughness change whose amounts are resolved when the effect applies, such as rampage
/// (702.23a): "+N/+N for each creature blocking it beyond the first".
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariablePowerToughness {
    pub power: terms::Amount,
    pub toughness: terms::Amount,
}

impl logic::Gets for VariablePowerToughness {
    type Output = logic::Lasting;

    #[atomic_delegate(VariablePowerToughness, Gets)]
    fn kind(self) -> terms::EffectKind {}

    fn build(effect: logic::Effect) -> Self::Output {
        logic::Lasting::from(effect)
    }
}
