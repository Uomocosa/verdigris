use atomic_delegate_macros::atomic_delegates;

use crate::logic;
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
    /// `part` is one non-mana cost action (`tap(..)`, or a
    /// `CostPart`); mana or several actions joined with `&` cannot pay a symbol, so
    /// they become a part no game can pay, never a free symbol.
    pub fn with(self, part: impl Into<logic::Cost>) -> terms::Modification {}

    /// The change that lets a player matching `payer`, chosen by the caster as the spell is
    /// cast, pay mana of the symbol themselves (702.132a: “you may choose another player. …
    /// the player you chose may pay for any amount of the generic mana”). There is no `.with`
    /// part: the payer pays with mana, not with a non-mana action.
    pub fn by(self, payer: impl Into<logic::Filter>) -> terms::Modification {}
}
