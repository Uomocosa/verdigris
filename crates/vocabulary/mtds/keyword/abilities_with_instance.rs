use crate::logic;
use crate::terms;

pub fn abilities_with_instance(
    keyword: &logic::Keyword,
    instance: u32,
) -> Vec<terms::Modification> {
    (keyword.abilities)(keyword.params.as_ref(), keyword.card_text.as_ref())
        .into_iter()
        .map(|mut modification| {
            modification.stamp_instance(keyword.id, instance);
            modification
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::abilities_with_instance;

    #[test]
    fn test_usage() {
        let plain = logic::Keyword::from_plain(terms::KeywordId("test/plain"), Vec::new);
        assert_eq!(abilities_with_instance(&plain, 2), Vec::new());
        let squad = keywords::squad(cost![2]);
        let stamped = abilities_with_instance(&squad, 1);
        assert_eq!(stamped.len(), 2);
        assert_eq!(
            stamped[0],
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
                terms::AdditionalCost {
                    instance: 1,
                    ..terms::AdditionalCost::optional(terms::KeywordId("702.157a/squad"), cost![2],)
                        .any_number_of_times()
                }
            ))))
        );
        let terms::Modification::Triggered(ability) = &stamped[1] else {
            panic!("squad's second ability is its enters triggered ability");
        };
        assert_eq!(
            ability.intervening_if,
            Some(
                crate::logic::Condition::PaidAdditionalCost(terms::KeywordId("702.157a/squad"), 1)
                    .of(crate::THIS)
                    | crate::logic::Condition::PaidAlternativeCost(
                        terms::KeywordId("702.157a/squad"),
                        1
                    )
                    .of(crate::THIS)
            )
        );
    }
}
