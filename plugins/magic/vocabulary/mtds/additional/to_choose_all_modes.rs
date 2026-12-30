use crate::logic;
use crate::terms;

pub const fn to_choose_all_modes(mut additional: logic::Additional) -> logic::Additional {
    additional.when = terms::AdditionalCostWhen::ToChooseAllModes;
    additional
}

#[cfg(test)]
mod tests {
    use crate::card_text::additional_cost;
    use crate::terms;

    use super::to_choose_all_modes;

    #[test]
    fn test_usage() {
        let builder = to_choose_all_modes(additional_cost(terms::KeywordId("test/x")));
        assert_eq!(builder.when, terms::AdditionalCostWhen::ToChooseAllModes);
    }
}
