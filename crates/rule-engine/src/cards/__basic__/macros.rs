#[macro_export]
macro_rules! mana {
    ($($symbol:tt),* $(,)?) => {
        $crate::cards::ManaPool::EMPTY$(.plus($crate::mana_symbol!($symbol)))*
    };
}

#[macro_export]
macro_rules! pt {
    (+$power:literal, +$toughness:literal $(,)?) => {
        $crate::cards::PowerToughness {
            power: $power,
            toughness: $toughness,
        }
    };
    (+$power:literal, -$toughness:literal $(,)?) => {
        $crate::cards::PowerToughness {
            power: $power,
            toughness: -$toughness,
        }
    };
    (-$power:literal, +$toughness:literal $(,)?) => {
        $crate::cards::PowerToughness {
            power: -$power,
            toughness: $toughness,
        }
    };
    (-$power:literal, -$toughness:literal $(,)?) => {
        $crate::cards::PowerToughness {
            power: -$power,
            toughness: -$toughness,
        }
    };
    ($power:expr, $toughness:expr $(,)?) => {
        $crate::cards::PowerToughness {
            power: $power,
            toughness: $toughness,
        }
    };
}

#[macro_export]
macro_rules! card {
    ($base:expr; $($ability:expr),* $(,)?) => {
        ($base).abilities([$($crate::abilities::Ability::from($ability)),*]).with_card(module_path!())
    };
}
