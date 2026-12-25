use crate::logic;
use crate::terms;

pub fn rather_than(effect: logic::Effect, _instead_of: terms::ManaCost) -> logic::RatherThan {
    let mana = match effect.kind {
        terms::EffectKind::Pay(scaled) => scaled.cost,
        _ => logic::Cost::default(),
    };
    logic::RatherThan {
        mana,
        parts: Vec::new(),
        condition: None,
        from: terms::ZoneName::Hand,
    }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::card_text::pay;
    use crate::cost;
    use crate::terms;
    use crate::terms::MANA_COST;

    use super::rather_than;

    #[test]
    fn test_usage() {
        let builder = rather_than(YOU.may(pay(cost![2, U])), MANA_COST);
        let modification: terms::Modification = builder.into();
        assert_eq!(
            modification,
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                terms::AlternativeCost {
                    id: terms::KeywordId(""),
                    instance: 0,
                    mana: cost![2, U],
                    parts: Vec::new(),
                    condition: None,
                    from: terms::ZoneName::Hand,
                    to_graveyard_if_not_cast: false,
                }
            ))))
        );
    }
}
