use crate::logic;

pub fn times(cost: logic::Cost, times: u32) -> logic::Cost {
    let colored = u8::try_from(times).unwrap_or(u8::MAX);
    logic::Cost {
        white: cost.white.saturating_mul(colored),
        blue: cost.blue.saturating_mul(colored),
        black: cost.black.saturating_mul(colored),
        red: cost.red.saturating_mul(colored),
        green: cost.green.saturating_mul(colored),
        colorless: cost.colorless.saturating_mul(colored),
        generic: cost.generic.saturating_mul(times),
        variable: cost.variable.saturating_mul(times),
        phyrexian: cost.phyrexian,
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;

    use super::times;

    #[test]
    fn test_usage() {
        assert_eq!(times(cost![1, G], 3), cost![3, G, G, G]);
        assert_eq!(times(logic::Cost::default(), 9), logic::Cost::default());
        assert_eq!(times(cost![2], 300), cost![600]);
        assert_eq!(times(cost![C], 2), cost![C, C]);
    }
}
