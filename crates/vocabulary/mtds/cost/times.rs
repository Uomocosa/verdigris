use crate::logic;

pub fn times(cost: logic::Cost, times: u32) -> logic::Cost {
    let colored = u8::try_from(times).unwrap_or(u8::MAX);
    let mut phyrexian = cost.phyrexian;
    for slot in &mut phyrexian {
        *slot = slot.saturating_mul(colored);
    }
    let mut phyrexian_hybrid = cost.phyrexian_hybrid;
    for slot in &mut phyrexian_hybrid {
        *slot = slot.saturating_mul(colored);
    }
    let mut hybrid = cost.hybrid;
    for slot in &mut hybrid {
        *slot = slot.saturating_mul(colored);
    }
    logic::Cost {
        white: cost.white.saturating_mul(colored),
        blue: cost.blue.saturating_mul(colored),
        black: cost.black.saturating_mul(colored),
        red: cost.red.saturating_mul(colored),
        green: cost.green.saturating_mul(colored),
        colorless: cost.colorless.saturating_mul(colored),
        generic: cost.generic.saturating_mul(times),
        variable: cost.variable.saturating_mul(times),
        phyrexian,
        phyrexian_hybrid,
        hybrid,
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::times;

    #[test]
    fn test_usage() {
        assert_eq!(times(cost![1, G], 3), cost![3, G, G, G]);
        assert_eq!(times(logic::Cost::default(), 9), logic::Cost::default());
        assert_eq!(times(cost![2], 300), cost![600]);
        assert_eq!(
            times(
                logic::Cost::default().with_phyrexian(crate::terms::Color::Red),
                3
            )
            .phyrexian_total(),
            3
        );
        assert_eq!(times(cost![C], 2), cost![C, C]);
        assert_eq!(
            times(
                logic::Cost::default().with_hybrid(terms::Color::Green, terms::Color::White),
                2
            ),
            logic::Cost::default()
                .with_hybrid(terms::Color::White, terms::Color::Green)
                .with_hybrid(terms::Color::Green, terms::Color::White),
            "107.4e: a repeated cost repeats its hybrid symbols"
        );
    }
}
