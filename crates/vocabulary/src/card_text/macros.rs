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
    () => {
        $crate::logic::Cost::default()
    };
    (@pip $cost:expr, W) => {
        $crate::logic::Cost { white: ($cost).white.saturating_add(1), ..$cost }
    };
    (@pip $cost:expr, U) => {
        $crate::logic::Cost { blue: ($cost).blue.saturating_add(1), ..$cost }
    };
    (@pip $cost:expr, B) => {
        $crate::logic::Cost { black: ($cost).black.saturating_add(1), ..$cost }
    };
    (@pip $cost:expr, R) => {
        $crate::logic::Cost { red: ($cost).red.saturating_add(1), ..$cost }
    };
    (@pip $cost:expr, G) => {
        $crate::logic::Cost { green: ($cost).green.saturating_add(1), ..$cost }
    };
    (@pip $cost:expr, C) => {
        $crate::logic::Cost { colorless: ($cost).colorless.saturating_add(1), ..$cost }
    };
    (@pip $cost:expr, X) => {
        $crate::logic::Cost { variable: ($cost).variable.saturating_add(1), ..$cost }
    };
    (@pip $cost:expr, $amount:literal) => {
        $crate::logic::Cost { generic: ($cost).generic.saturating_add($amount), ..$cost }
    };
    ($($symbol:tt),* $(,)?) => {{
        let mut cost = $crate::logic::Cost::default();
        $(cost = $crate::cost!(@pip cost, $symbol);)*
        cost
    }};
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
