use crate::logic;
use crate::terms;

pub fn by(_turn_up: logic::MayBeTurnedFaceUp, cost: impl Into<logic::Cost>) -> terms::Modification {
    let cost = cost.into();
    terms::Modification::Cost(Box::new(terms::ActionCost {
        id: terms::KeywordId(""),
        instance: 0,
        pay: logic::Cost {
            mana: logic::Mana::default(),
            parts: cost.parts,
        },
        condition: None,
        from: Some(terms::ZoneName::Battlefield),
        form: terms::CastFormKind::FaceDown,
        listed: None,
        turn_up_cost: Some(cost.mana),
        prototype_power_toughness: None,
        target: None,
        otherwise: None,

        rather_than: Some(terms::MANA_COST),
        when: terms::AdditionalCostWhen::Announced,
        repeatable: false,
    }))
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text::pay;
    use crate::cost;
    use crate::terms;

    use super::by;

    #[test]
    fn test_usage() {
        let turned = by(THIS.may_be_turned_face_up(), pay(cost![1, G]));
        assert!(
            matches!(
                turned,
                terms::Modification::Cost(ref casting)
                    if matches!(&**casting, alternative if alternative.rather_than.is_some() && (alternative.turn_up_cost == Some(cost![1, G])
                            && alternative.from == Some(terms::ZoneName::Battlefield)))
            ),
            "702.168d: pay the disguise cost, then turn the permanent face up"
        );
    }
}
