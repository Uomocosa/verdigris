use crate::logic;
use crate::terms;

pub fn alternative_cost(keyword: &logic::Keyword) -> Option<terms::AlternativeCost> {
    keyword
        .params::<terms::AlternativeCost>()
        .cloned()
        .or_else(|| keyword.params::<terms::PlotAbility>().map(|ability| ability.cast.clone()))
        .or_else(|| keyword.params::<terms::ForetellAbility>().map(|ability| ability.cast.clone()))
        .or_else(|| {
            if keyword.id != terms::KeywordId("702.160a/prototype") {
                return None;
            }
            keyword.params::<(logic::Cost, terms::PowerToughness)>().map(
                |(cost, power_toughness)| {
                    terms::PrototypeAbility::new(keyword.id, *cost, *power_toughness)
                        .alternative_cost()
                },
            )
        })
        .or_else(|| {
            keyword.abilities().into_iter().find_map(|modification| match modification {
                terms::Modification::CastingCost(cost) => match *cost {
                    terms::CastingCost::Alternative(alternative) => Some(*alternative),
                    terms::CastingCost::Additional(_) => None,
                },
                _ => None,
            })
        })
}

#[cfg(test)]
mod tests {
    use crate::card_text::{instant, sorcery};
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::spell_being_cast;
    use crate::terms;

    use super::alternative_cost;

    #[test]
    fn test_usage() {
        let flashback = keywords::flashback(cost![2, U]);
        assert_eq!(
            alternative_cost(&flashback),
            Some(terms::AlternativeCost {
                condition: Some(spell_being_cast().is_a(instant() | sorcery())),
                ..terms::AlternativeCost::mana_only(
                    terms::KeywordId("702.34a/flashback"),
                    cost![2, U],
                    terms::ZoneName::Graveyard,
                )
            })
        );
        let prowl = keywords::prowl(cost![2, U]);
        let cost = alternative_cost(&prowl).unwrap();
        assert_eq!(cost.id, terms::KeywordId("702.76a/prowl"));
        assert_eq!(cost.mana, cost![2, U]);
        assert!(cost.condition.is_some());
        let plain = logic::Keyword::from_plain(terms::KeywordId("test/plain"), Vec::new);
        assert_eq!(alternative_cost(&plain), None);
    }
}
