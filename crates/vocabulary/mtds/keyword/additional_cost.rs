use crate::logic;
use crate::terms;

pub fn additional_cost(keyword: &logic::Keyword) -> Option<terms::ActionCost> {
    keyword
        .params::<terms::ActionCost>()
        .cloned()
        .filter(|cost| cost.rather_than.is_none())
        .or_else(|| {
            keyword.abilities().into_iter().find_map(|modification| match modification {
                terms::Modification::Cost(cost) if cost.rather_than.is_none() => Some(*cost),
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
            Some(terms::ActionCost::optional(
                terms::KeywordId("702.33a/kicker"),
                cost![1, U],
            ))
        );
        let prowl = keywords::prowl(cost![2, U]);
        assert_eq!(additional_cost(&prowl), None);
    }
}
