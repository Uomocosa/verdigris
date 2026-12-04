use verdigris_rule_engine::cards;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManaPip {
    Generic(u32),
    X,
    Colored(cards::Color),
    Colorless,
    Snow,
    Hybrid(cards::Color, cards::Color),
    TwoHybrid(cards::Color),
    Phyrexian(cards::Color),
    PhyrexianHybrid(cards::Color, cards::Color),
    ColorlessHybrid(cards::Color),
}

impl ManaPip {
    #[must_use]
    pub fn from_cost(cost: &cards::Cost) -> Vec<Self> {
        let mut pips = Vec::new();
        if cost.variable > 0 {
            pips.push(Self::X);
        }
        if cost.generic > 0 {
            pips.push(Self::Generic(cost.generic));
        }
        for (count, color) in [
            (cost.white, cards::Color::White),
            (cost.blue, cards::Color::Blue),
            (cost.black, cards::Color::Black),
            (cost.red, cards::Color::Red),
            (cost.green, cards::Color::Green),
        ] {
            let is_phyrexian = cost.phyrexian == Some(color);
            if is_phyrexian {
                pips.push(Self::Phyrexian(color));
            }
            for _ in 0..count.saturating_sub(u8::from(is_phyrexian)) {
                pips.push(Self::Colored(color));
            }
        }
        pips
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards;

    use super::ManaPip;

    #[test]
    fn test_usage() {
        let bears = cards::Cost::default()
            .plus(cards::ManaSymbol::Generic(1))
            .plus(cards::ManaSymbol::Green);
        assert_eq!(
            ManaPip::from_cost(&bears),
            vec![ManaPip::Generic(1), ManaPip::Colored(cards::Color::Green)]
        );
        let variable = cards::Cost::default()
            .with_variable()
            .plus(cards::ManaSymbol::Generic(2))
            .plus(cards::ManaSymbol::Red);
        assert_eq!(
            ManaPip::from_cost(&variable),
            vec![
                ManaPip::X,
                ManaPip::Generic(2),
                ManaPip::Colored(cards::Color::Red)
            ]
        );
        let phyrexian = cards::Cost::default().with_phyrexian(cards::Color::White);
        assert_eq!(
            ManaPip::from_cost(&phyrexian),
            vec![ManaPip::Phyrexian(cards::Color::White)]
        );
        assert_eq!(
            ManaPip::from_cost(&cards::Cost::default()),
            Vec::<ManaPip>::new()
        );
    }
}
