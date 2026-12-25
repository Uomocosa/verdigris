use crate::logic;
use crate::terms;

pub fn additional_cost(keyword: &logic::Keyword) -> Option<terms::AdditionalCost> {
    keyword.params::<terms::AdditionalCost>().cloned().or_else(|| {
        keyword.abilities().into_iter().find_map(|modification| match modification {
            terms::Modification::CastingCost(cost) => match *cost {
                terms::CastingCost::Additional(additional) => Some(*additional),
                terms::CastingCost::Alternative(_) => None,
            },
            _ => None,
        })
    })
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::keywords;
    use crate::terms;

    use super::additional_cost;

    #[test]
    fn test_usage() {
        let kicker = keywords::kicker(cost![1, U]);
        assert_eq!(
            additional_cost(&kicker),
            Some(terms::AdditionalCost::optional(
                terms::KeywordId("702.33a/kicker"),
                cost![1, U],
            ))
        );
        let prowl = keywords::prowl(cost![2, U]);
        assert_eq!(additional_cost(&prowl), None);
    }
}
