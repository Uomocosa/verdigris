use crate::logic;
use crate::terms;

pub fn reduced_by(cost: logic::Cost, reduction: logic::Cost) -> logic::Cost {
    let white = cost.white.saturating_sub(reduction.white);
    let blue = cost.blue.saturating_sub(reduction.blue);
    let black = cost.black.saturating_sub(reduction.black);
    let red = cost.red.saturating_sub(reduction.red);
    let green = cost.green.saturating_sub(reduction.green);
    let colorless = cost.colorless.saturating_sub(reduction.colorless);
    let spill = u32::from(reduction.white.saturating_sub(cost.white))
        .saturating_add(u32::from(reduction.blue.saturating_sub(cost.blue)))
        .saturating_add(u32::from(reduction.black.saturating_sub(cost.black)))
        .saturating_add(u32::from(reduction.red.saturating_sub(cost.red)))
        .saturating_add(u32::from(reduction.green.saturating_sub(cost.green)))
        .saturating_add(u32::from(
            reduction.colorless.saturating_sub(cost.colorless),
        ));
    let phyrexian = match cost.phyrexian {
        Some(terms::Color::White) if white == 0 => None,
        Some(terms::Color::Blue) if blue == 0 => None,
        Some(terms::Color::Black) if black == 0 => None,
        Some(terms::Color::Red) if red == 0 => None,
        Some(terms::Color::Green) if green == 0 => None,
        phyrexian => phyrexian,
    };
    logic::Cost {
        white,
        blue,
        black,
        red,
        green,
        colorless,
        generic: cost.generic.saturating_sub(reduction.generic.saturating_add(spill)),
        variable: cost.variable,
        phyrexian,
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(cost![2, R].reduced_by(cost![1]), cost![1, R]);
        assert_eq!(cost![R].reduced_by(cost![1]), cost![R]);
        assert_eq!(cost![C].reduced_by(cost![1]), cost![C]);
        assert_eq!(cost![3].reduced_by(cost![W]), cost![2]);
        assert_eq!(cost![3].reduced_by(cost![C]), cost![2]);
        assert_eq!(cost![1, W].reduced_by(cost![W, W]), logic::Cost::default());
        assert_eq!(cost![2, W].reduced_by(cost![W, W]), cost![1]);
        assert_eq!(cost![1, C].reduced_by(cost![C, C]), logic::Cost::default());
        assert_eq!(cost![1].reduced_by(cost![5]), logic::Cost::default());
        assert_eq!(
            cost![1].with_variable().reduced_by(cost![1]),
            logic::Cost::default().with_variable()
        );
        let phyrexian = logic::Cost::default().with_phyrexian(terms::Color::Red);
        assert_eq!(phyrexian.reduced_by(cost![1]), phyrexian);
        assert_eq!(phyrexian.reduced_by(cost![R]), logic::Cost::default());
    }
}
