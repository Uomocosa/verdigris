use crate::logic;
use crate::terms;

pub const fn for_each_mode_beyond_first(mut additional: logic::Additional) -> logic::Additional {
    additional.when = terms::AdditionalCostWhen::ForEachModeBeyondFirst;
    additional
}

#[cfg(test)]
mod tests {
    use crate::card_text::additional_cost;
    use crate::terms;

    use super::for_each_mode_beyond_first;

    #[test]
    fn test_usage() {
        let builder = for_each_mode_beyond_first(additional_cost(terms::KeywordId("test/x")));
        assert_eq!(
            builder.when,
            terms::AdditionalCostWhen::ForEachModeBeyondFirst
        );
    }
}
