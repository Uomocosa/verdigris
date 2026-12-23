/// The mana a `MayPay` change may stand in for: each colored mana symbol (a hybrid symbol is
/// colored, 107.4e) or each generic mana. {C} is not generic (107.4c), so it is neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaidSymbol {
    Colored,
    Generic,
}
