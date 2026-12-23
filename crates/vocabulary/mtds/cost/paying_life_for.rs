use crate::logic;
use crate::terms;

pub fn paying_life_for(mut cost: logic::Cost, symbols: &[terms::ManaSymbol]) -> logic::Cost {
    for symbol in symbols {
        match *symbol {
            terms::ManaSymbol::Phyrexian(color) => {
                let slot = logic::phyrexian_index(color);
                let paid = cost.phyrexian.get_mut(slot).is_some_and(|held| *held > 0);
                if paid {
                    if let Some(held) = cost.phyrexian.get_mut(slot) {
                        *held = held.saturating_sub(1);
                    }
                    match color {
                        terms::Color::White => {
                            cost.white = cost.white.saturating_sub(1);
                        }
                        terms::Color::Blue => {
                            cost.blue = cost.blue.saturating_sub(1);
                        }
                        terms::Color::Black => {
                            cost.black = cost.black.saturating_sub(1);
                        }
                        terms::Color::Red => {
                            cost.red = cost.red.saturating_sub(1);
                        }
                        terms::Color::Green => {
                            cost.green = cost.green.saturating_sub(1);
                        }
                    }
                }
            }
            terms::ManaSymbol::PhyrexianHybrid(first, second) => {
                let slot = logic::phyrexian_hybrid_index(first, second);
                if let Some(held) = cost.phyrexian_hybrid.get_mut(slot) {
                    *held = held.saturating_sub(1);
                }
            }
            _ => {}
        }
    }
    cost
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::paying_life_for;

    #[test]
    fn test_usage() {
        let gut_shot = logic::Cost::default().with_phyrexian(terms::Color::Red);
        assert_eq!(
            paying_life_for(gut_shot, &[terms::ManaSymbol::Phyrexian(terms::Color::Red)]),
            logic::Cost::default()
        );
        let tamiyo = logic::Cost {
            generic: 2,
            green: 1,
            blue: 1,
            ..logic::Cost::default()
        }
        .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue);
        assert_eq!(
            paying_life_for(
                tamiyo,
                &[terms::ManaSymbol::PhyrexianHybrid(
                    terms::Color::Blue,
                    terms::Color::Green,
                )],
            ),
            logic::Cost {
                generic: 2,
                green: 1,
                blue: 1,
                ..logic::Cost::default()
            }
        );
        assert_eq!(
            paying_life_for(
                logic::Cost::default(),
                &[terms::ManaSymbol::Phyrexian(terms::Color::Red)],
            ),
            logic::Cost::default(),
            "107.4f: a symbol that is not in the cost is left alone"
        );
    }
}
