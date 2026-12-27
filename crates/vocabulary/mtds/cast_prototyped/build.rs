use crate::logic;
use crate::terms;

pub fn build(prototyped: &logic::CastPrototyped) -> terms::Modification {
    let ability = terms::PrototypeAbility::new(
        terms::KeywordId(""),
        prototyped.cost,
        prototyped.power_toughness.unwrap_or_default(),
    );
    terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
        ability.alternative_cost(),
    ))))
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::cost;
    use crate::pt;
    use crate::terms;

    use super::build;

    #[test]
    fn test_usage() {
        assert_eq!(
            build(&crate::card_text::cast_prototyped(THIS).using(cost![3, G, G], pt!(3, 5))),
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                terms::AlternativeCost {
                    form: terms::CastFormKind::Prototype,
                    ..terms::AlternativeCost::mana_only(
                        terms::KeywordId(""),
                        cost![3, G, G],
                        terms::ZoneName::Hand,
                    )
                }
            )))),
            "702.160a: the cost carries the prototyped form, from hand"
        );
    }
}
