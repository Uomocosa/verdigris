use crate::logic;
use crate::terms;

pub const fn alternative_cost(ability: &terms::PrototypeAbility) -> terms::ActionCost {
    terms::ActionCost {
        id: ability.id,
        instance: 0,
        pay: logic::Cost {
            mana: ability.cost,
            parts: Vec::new(),
        },
        condition: None,
        from: Some(terms::ZoneName::Hand),
        form: terms::CastFormKind::Prototype,
        listed: None,
        turn_up_cost: None,
        prototype_power_toughness: Some(ability.power_toughness),
        target: None,
        otherwise: None,
        rather_than: Some(terms::MANA_COST),
        when: terms::AdditionalCostWhen::Announced,
        repeatable: false,
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::pt;
    use crate::terms;

    use super::alternative_cost;

    #[test]
    fn test_usage() {
        let ability = terms::PrototypeAbility::new(
            terms::KeywordId("702.160a/prototype"),
            cost![3, G, G],
            pt!(3, 5),
        );
        assert_eq!(
            alternative_cost(&ability),
            terms::ActionCost {
                form: terms::CastFormKind::Prototype,
                prototype_power_toughness: Some(pt!(3, 5)),
                ..terms::ActionCost::mana_only(
                    terms::KeywordId("702.160a/prototype"),
                    cost![3, G, G],
                    terms::ZoneName::Hand
                )
            },
            "702.160a: prototype says its form on its cost"
        );
    }
}
