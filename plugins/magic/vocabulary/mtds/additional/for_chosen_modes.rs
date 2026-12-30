use crate::logic;
use crate::terms;

pub const fn for_chosen_modes(mut additional: logic::Additional) -> logic::Additional {
    additional.when = terms::AdditionalCostWhen::ForChosenMode;
    additional
}

#[cfg(test)]
mod tests {
    use crate::card_text::additional_cost;
    use crate::terms;

    use super::for_chosen_modes;

    #[test]
    fn test_usage() {
        let builder = for_chosen_modes(additional_cost(terms::KeywordId("test/x")));
        assert_eq!(builder.when, terms::AdditionalCostWhen::ForChosenMode);
    }
}
