#[macro_export]
macro_rules! mana_symbol {
    (W) => {
        $crate::cards::ManaSymbol::White
    };
    (U) => {
        $crate::cards::ManaSymbol::Blue
    };
    (B) => {
        $crate::cards::ManaSymbol::Black
    };
    (R) => {
        $crate::cards::ManaSymbol::Red
    };
    (G) => {
        $crate::cards::ManaSymbol::Green
    };
    (C) => {
        $crate::cards::ManaSymbol::Colorless
    };
    ($amount:literal) => {
        $crate::cards::ManaSymbol::Generic($amount)
    };
}

#[macro_export]
macro_rules! cost {
    (X $(,)?) => {
        $crate::cards::Cost::default().with_variable()
    };
    ($($symbol:tt),* $(,)?) => {
        $crate::cards::Cost::default()$(.plus($crate::mana_symbol!($symbol)))*
    };
}
