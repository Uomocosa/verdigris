use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PowerToughness {
    pub power: i32,
    pub toughness: i32,
}

impl logic::Gets for PowerToughness {
    #[atomic_delegate(PowerToughness, Gets)]
    fn kind(self) -> terms::EffectKind {}
}
