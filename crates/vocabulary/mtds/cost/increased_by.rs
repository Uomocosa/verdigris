use crate::logic;

pub fn increased_by(cost: logic::Cost, other: logic::Cost) -> logic::Cost {
    let mut phyrexian = cost.phyrexian;
    for (slot, added) in phyrexian.iter_mut().zip(other.phyrexian) {
        *slot = slot.saturating_add(added);
    }
    let mut phyrexian_hybrid = cost.phyrexian_hybrid;
    for (slot, added) in phyrexian_hybrid.iter_mut().zip(other.phyrexian_hybrid) {
        *slot = slot.saturating_add(added);
    }
    let mut hybrid = cost.hybrid;
    for (slot, added) in hybrid.iter_mut().zip(other.hybrid) {
        *slot = slot.saturating_add(added);
    }
    logic::Cost {
        white: cost.white.saturating_add(other.white),
        blue: cost.blue.saturating_add(other.blue),
        black: cost.black.saturating_add(other.black),
        red: cost.red.saturating_add(other.red),
        green: cost.green.saturating_add(other.green),
        colorless: cost.colorless.saturating_add(other.colorless),
        generic: cost.generic.saturating_add(other.generic),
        variable: cost.variable.saturating_add(other.variable),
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
        assert_eq!(phyrexian.increased_by(cost![1]).phyrexian_total(), 1);
        assert_eq!(
            logic::Cost::default().increased_by(phyrexian).phyrexian_total(),
            1
        );
        assert_eq!(
            phyrexian
                .increased_by(logic::Cost::default().with_phyrexian(terms::Color::Blue))
                .phyrexian_total(),
            2,
            "107.4f: two different Phyrexian symbols both stay flagged"
        );
        assert_eq!(
            phyrexian
                .increased_by(
                    logic::Cost::default()
                        .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue,)
                )
                .phyrexian_total(),
            2
        );
        let hybrid = logic::Cost::default().with_hybrid(terms::Color::Green, terms::Color::White);
        assert_eq!(
            hybrid.increased_by(hybrid).mana_value(),
            2,
            "107.4e: a hybrid symbol stays a hybrid symbol when costs add"
        );
        assert_eq!(
            hybrid.increased_by(hybrid),
            logic::Cost::default()
                .with_hybrid(terms::Color::White, terms::Color::Green)
                .with_hybrid(terms::Color::Green, terms::Color::White)
        );
    }
}
