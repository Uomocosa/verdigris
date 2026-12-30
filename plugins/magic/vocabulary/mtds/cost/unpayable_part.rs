use crate::logic;
use crate::terms;

pub fn unpayable_part() -> terms::CostPart {
    terms::CostPart::Sacrifice {
        count: 1,
        filter: logic::Filter::from_condition(!logic::Condition::True),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::unpayable_part;

    #[test]
    fn test_usage() {
        let part = unpayable_part();
        assert_eq!(logic::Cost::not_a_cost().parts, vec![part.clone()]);
        assert_eq!(part.count(), 1);
    }
}
