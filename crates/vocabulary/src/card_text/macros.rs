#[macro_export]
macro_rules! mana_symbol {
    (W) => {
        $crate::terms::ManaSymbol::White
    };
    (U) => {
        $crate::terms::ManaSymbol::Blue
    };
    (B) => {
        $crate::terms::ManaSymbol::Black
    };
    (R) => {
        $crate::terms::ManaSymbol::Red
    };
    (G) => {
        $crate::terms::ManaSymbol::Green
    };
    (C) => {
        $crate::terms::ManaSymbol::Colorless
    };
    ($amount:literal) => {
        $crate::terms::ManaSymbol::Generic($amount)
    };
}

#[macro_export]
macro_rules! cost {
    (X $(,)?) => {
        $crate::logic::Cost::default().with_variable()
    };
    ($($symbol:tt),* $(,)?) => {
        $crate::logic::Cost::default()$(.plus($crate::mana_symbol!($symbol)))*
    };
}

#[macro_export]
macro_rules! pt {
    (+$power:literal, +$toughness:literal $(,)?) => {
        $crate::terms::PowerToughness {
            power: $power,
            toughness: $toughness,
        }
    };
    (+$power:literal, -$toughness:literal $(,)?) => {
        $crate::terms::PowerToughness {
            power: $power,
            toughness: -$toughness,
        }
    };
    (-$power:literal, +$toughness:literal $(,)?) => {
        $crate::terms::PowerToughness {
            power: -$power,
            toughness: $toughness,
        }
    };
    (-$power:literal, -$toughness:literal $(,)?) => {
        $crate::terms::PowerToughness {
            power: -$power,
            toughness: -$toughness,
        }
    };
    (+$power:expr, +$toughness:expr $(,)?) => {
        $crate::terms::VariablePowerToughness {
            power: $crate::terms::Amount::from($power),
            toughness: $crate::terms::Amount::from($toughness),
        }
    };
    (+$power:expr, -$toughness:expr $(,)?) => {
        $crate::terms::PowerToughness {
            power: $power,
            toughness: -$toughness,
        }
    };
    (-$power:expr, +$toughness:expr $(,)?) => {
        $crate::terms::PowerToughness {
            power: -$power,
            toughness: $toughness,
        }
    };
    (-$power:expr, -$toughness:expr $(,)?) => {
        $crate::terms::PowerToughness {
            power: -$power,
            toughness: -$toughness,
        }
    };
    ($power:expr, $toughness:expr $(,)?) => {
        $crate::terms::PowerToughness {
            power: $power,
            toughness: $toughness,
        }
    };
}

#[macro_export]
macro_rules! card {
    ($base:expr; $($ability:expr),* $(,)?) => {
        ($base).abilities([$($crate::logic::Ability::from($ability)),*])
            .with_card(module_path!())
    };
}

#[macro_export]
macro_rules! modifications {
    ($($modification:expr),* $(,)?) => {
        vec![$($crate::terms::Modification::from($modification)),*]
    };
}
