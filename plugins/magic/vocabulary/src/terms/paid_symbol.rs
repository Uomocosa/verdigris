/// The mana a `MayPay` change may stand in for: each colored mana symbol (a hybrid symbol is
/// colored, 107.4e) or each generic mana. {C} is not generic (107.4c), so it is neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PaidSymbol {
    Colored,
    Generic,
}

/// “For each colored mana in this spell’s total cost” (702.51a).
pub const COLORED: PaidSymbol = PaidSymbol::Colored;

/// “For each generic mana in this spell’s total cost” (702.51a, 702.66a, 702.126a).
pub const GENERIC: PaidSymbol = PaidSymbol::Generic;

#[cfg(test)]
mod tests {
    use super::{COLORED, GENERIC, PaidSymbol};

    #[test]
    fn test_usage() {
        assert_eq!(COLORED, PaidSymbol::Colored);
        assert_eq!(GENERIC, PaidSymbol::Generic);
    }
}
