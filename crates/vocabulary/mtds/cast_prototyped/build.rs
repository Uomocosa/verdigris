use crate::logic;
use crate::terms;

pub fn build(prototyped: &logic::CastPrototyped) -> terms::Modification {
    let ability = terms::PrototypeAbility::new(
        terms::KeywordId(""),
        prototyped.cost,
        prototyped.power_toughness.unwrap_or_default(),
    );
    let mut cost = ability.alternative_cost();
    if prototyped.power_toughness.is_none() {
        cost.prototype_power_toughness = None;
    }
    terms::Modification::Cost(Box::new(cost))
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
            terms::Modification::Cost(Box::new(terms::ActionCost {
                form: terms::CastFormKind::Prototype,
                prototype_power_toughness: Some(pt!(3, 5)),
                ..terms::ActionCost::mana_only(
                    terms::KeywordId(""),
                    cost![3, G, G],
                    terms::ZoneName::Hand,
                )
            })),
            "702.160a: the cost carries the prototyped form, from hand"
        );
    }
}
