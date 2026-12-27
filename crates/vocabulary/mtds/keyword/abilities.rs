use crate::logic;
use crate::terms;

pub fn abilities(keyword: &logic::Keyword) -> Vec<terms::Modification> {
    (keyword.abilities)(keyword.params.as_ref(), keyword.card_text.as_ref())
        .into_iter()
        .map(|mut modification| {
            modification.stamp_instance(keyword.id, 0);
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

    use super::abilities;

    #[test]
    fn test_usage() {
        let plain = logic::Keyword::from_plain(terms::KeywordId("test/plain"), Vec::new);
        assert_eq!(abilities(&plain), Vec::new());
        let prowl = keywords::prowl(cost![2, U]);
        let stamped = abilities(&prowl);
        assert_eq!(stamped.len(), 1);
        assert_eq!(
            stamped[0],
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                terms::AlternativeCost {
                    form: terms::CastFormKind::Alternative,
                    id: terms::KeywordId("702.76a/prowl"),
                    instance: 0,
                    mana: cost![2, U],
                    parts: Vec::new(),
                    condition: prowl.alternative_cost().unwrap().condition,
                    from: terms::ZoneName::Hand,
                    listed: None,
                    turn_up_cost: None,
                    target: None,
                    to_graveyard_if_not_cast: false,
                }
            ))))
        );
    }
}
