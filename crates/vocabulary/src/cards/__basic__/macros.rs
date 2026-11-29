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
        ($base).abilities([$($crate::abilities::Ability::from($ability)),*])
    };
}

#[cfg(test)]
mod tests {
    use crate::abilities;
    use crate::cards;
    use crate::effects;

    #[test]
    fn test_usage() {
        assert_eq!(
            pt!(2, 2),
            cards::PowerToughness {
                power: 2,
                toughness: 2
            }
        );
        assert_eq!(
            pt!(-13, -13),
            cards::PowerToughness {
                power: -13,
                toughness: -13
            }
        );
        assert_eq!(
            pt!(+2, -3),
            cards::PowerToughness {
                power: 2,
                toughness: -3
            }
        );
        assert_eq!(
            pt!(-2, +3),
            cards::PowerToughness {
                power: -2,
                toughness: 3
            }
        );
        let power = 4;
        assert_eq!(
            pt!(power, 5),
            cards::PowerToughness {
                power: 4,
                toughness: 5
            }
        );
        let definition = card! {
            cards::creature("Grizzly Bears", cost![1, G], pt!(2, 2));
            effects::draw(1),
        };
        assert_eq!(
            definition.text,
            vec![abilities::Ability::from(effects::draw(1))]
        );
    }
}
