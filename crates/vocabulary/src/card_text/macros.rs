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
    (@color W) => {
        $crate::terms::Color::White
    };
    (@color U) => {
        $crate::terms::Color::Blue
    };
    (@color B) => {
        $crate::terms::Color::Black
    };
    (@color R) => {
        $crate::terms::Color::Red
    };
    (@color G) => {
        $crate::terms::Color::Green
    };
    (@pip $cost:expr, $first:tt / $second:tt) => {
        ($cost).with_hybrid(
            $crate::cost!(@color $first),
            $crate::cost!(@color $second),
        )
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
    (@muncher $cost:tt) => {
        $cost
    };
    (@muncher $cost:tt $first:tt / $second:tt, $($rest:tt)*) => {{
        let $cost = $crate::cost!(@pip $cost, $first / $second);
        $crate::cost!(@muncher $cost $($rest)*)
    }};
    (@muncher $cost:tt $first:tt / $second:tt) => {
        $crate::cost!(@pip $cost, $first / $second)
    };
    (@muncher $cost:tt $symbol:tt, $($rest:tt)*) => {{
        let $cost = $crate::cost!(@pip $cost, $symbol);
        $crate::cost!(@muncher $cost $($rest)*)
    }};
    (@muncher $cost:tt $symbol:tt) => {
        $crate::cost!(@pip $cost, $symbol)
    };
    ($($input:tt)*) => {{
        let mut cost = $crate::logic::Cost::default();
        cost = $crate::cost!(@muncher cost $($input)*);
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
