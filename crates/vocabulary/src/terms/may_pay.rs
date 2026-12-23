use atomic_delegate_macros::atomic_delegates;

use crate::terms;

/// A payment option for the total cost of a spell (702.51a, 702.66a, 702.126a).
///
/// "For each generic mana in this spell's total cost, you may ..." names the mana, then what pays
/// it. The change is named by `THIS.may_pay(symbol)` and finished by `.with(part)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MayPay {
    pub symbol: terms::PaidSymbol,
}

#[atomic_delegates]
impl MayPay {
    /// The change that lets the caster pay each mana of the symbol with `part` instead.
    pub const fn with(self, part: terms::CastCostPart) -> terms::Modification {}
}
