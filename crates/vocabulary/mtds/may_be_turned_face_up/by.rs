use crate::logic;
use crate::terms;

pub fn by(
    _turn_up: logic::MayBeTurnedFaceUp,
    cost: impl Into<logic::CostExpr>,
) -> terms::Modification {
    let cost = cost.into();
    terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
        terms::AlternativeCost {
            id: terms::KeywordId(""),
            instance: 0,
            mana: logic::Cost::default(),
            parts: cost.parts,
            condition: None,
            from: terms::ZoneName::Battlefield,
            form: terms::CastFormKind::FaceDown,
            listed: None,
            turn_up_cost: Some(cost.mana),
            target: None,
            to_graveyard_if_not_cast: false,
        },
    ))))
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
                terms::Modification::CastingCost(ref casting)
                    if matches!(&**casting, terms::CastingCost::Alternative(alternative)
                        if alternative.turn_up_cost == Some(cost![1, G])
                            && alternative.from == terms::ZoneName::Battlefield)
            ),
            "702.168d: pay the disguise cost, then turn the permanent face up"
        );
    }
}
