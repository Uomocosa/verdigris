use crate::logic;

pub fn increased_by(cost: logic::Cost, other: logic::Cost) -> logic::Cost {
    logic::Cost {
        white: cost.white.saturating_add(other.white),
        blue: cost.blue.saturating_add(other.blue),
        black: cost.black.saturating_add(other.black),
        red: cost.red.saturating_add(other.red),
        green: cost.green.saturating_add(other.green),
        colorless: cost.colorless.saturating_add(other.colorless),
        generic: cost.generic.saturating_add(other.generic),
        variable: cost.variable.saturating_add(other.variable),
        phyrexian: other.phyrexian.or(cost.phyrexian),
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(cost![R].increased_by(cost![1]), cost![1, R]);
        assert_eq!(cost![2, W].increased_by(cost![1, W]), cost![3, W, W]);
        assert_eq!(cost![C].increased_by(cost![C]), cost![C, C]);
        assert_eq!(
            logic::Cost {
                white: u8::MAX,
                ..logic::Cost::default()
            }
            .increased_by(cost![W])
            .white,
            u8::MAX
        );
        assert_eq!(
            logic::Cost::default().with_variable().increased_by(cost![X]).variable,
            2
        );
        let phyrexian = logic::Cost::default().with_phyrexian(terms::Color::Red);
        assert_eq!(phyrexian.increased_by(cost![1]).red, 1);
        assert_eq!(phyrexian.increased_by(cost![1]).generic, 1);
        assert_eq!(
            phyrexian.increased_by(cost![1]).phyrexian,
            Some(terms::Color::Red)
        );
        assert_eq!(
            logic::Cost::default().increased_by(phyrexian).phyrexian,
            Some(terms::Color::Red)
        );
        assert_eq!(
            phyrexian
                .increased_by(logic::Cost::default().with_phyrexian(terms::Color::Blue))
                .phyrexian,
            Some(terms::Color::Blue)
        );
    }
}
