use crate::logic;
use crate::terms;

pub fn additional_cost_with_instance(
    keyword: &logic::Keyword,
    instance: u32,
) -> Option<terms::AdditionalCost> {
    keyword
        .params::<terms::AdditionalCost>()
        .cloned()
        .map(|mut cost| {
            cost.instance = instance;
            cost
        })
        .or_else(|| {
            keyword.abilities_with_instance(instance).into_iter().find_map(|modification| {
                match modification {
                    terms::Modification::CastingCost(cost) => match *cost {
                        terms::CastingCost::Additional(additional) => Some(*additional),
                        terms::CastingCost::Alternative(_) => None,
                    },
                    _ => None,
                }
            })
        })
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::keywords;
    use crate::terms;

    use super::additional_cost_with_instance;

    #[test]
    fn test_usage() {
        let squad = keywords::squad(cost![2]);
        assert_eq!(
            additional_cost_with_instance(&squad, 1),
            Some(terms::AdditionalCost {
                instance: 1,
                ..terms::AdditionalCost::optional(terms::KeywordId("702.157a/squad"), cost![2],)
                    .any_number_of_times()
            })
        );
        let prowl = keywords::prowl(cost![2, U]);
        assert_eq!(additional_cost_with_instance(&prowl, 1), None);
    }
}
