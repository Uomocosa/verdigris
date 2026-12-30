use crate::logic;
use crate::terms;

pub fn bit_and_bitand_tap_others(cost: logic::Mana, tap_others: terms::TapOthers) -> logic::Cost {
    logic::Cost {
        mana: cost,
        parts: vec![terms::CostPart::TapOthers(tap_others)],
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::bit_and_bitand_tap_others;

    #[test]
    fn test_usage() {
        let activation =
            bit_and_bitand_tap_others(cost![2], terms::TapOthers::TotalPower(terms::TotalPower(1)));
        assert_eq!(activation.mana, cost![2]);
        assert_eq!(
            activation.tap_others(),
            Some(terms::TapOthers::TotalPower(terms::TotalPower(1)))
        );
        assert_eq!(activation.permanent(), None);
        assert_eq!(activation.self_cost(), None);
        let station = bit_and_bitand_tap_others(cost![0], terms::TapOthers::OneOther);
        assert_eq!(station.tap_others(), Some(terms::TapOthers::OneOther));
    }
}
