use crate::logic;
use crate::terms;

pub fn with(
    permission: logic::MayCastFrom,
    paid: impl Into<logic::CostExpr>,
) -> Vec<terms::Modification> {
    let paid = paid.into();
    let zone = terms::ZoneName::from(permission.zone);
    let cost = logic::Additional {
        id: terms::KeywordId(""),
        mana: paid.mana,
        parts: paid.parts,
        from: Some(zone),
        when: terms::AdditionalCostWhen::Announced,
        repeatable: false,
    };
    vec![permission.build(), terms::Modification::from(cost)]
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::LAND;
    use crate::THIS;
    use crate::card_text::{card_type, discard, one};
    use crate::terms;

    use super::with;

    #[test]
    fn test_usage() {
        let modifications = with(
            THIS.may_be_cast_from(GRAVEYARD),
            discard(one(card_type(LAND))),
        );
        assert_eq!(modifications.len(), 2);
        assert!(matches!(
            modifications[1],
            terms::Modification::CastingCost(ref cost)
                if matches!(&**cost, terms::CastingCost::Additional(additional)
                    if additional.from == Some(terms::ZoneName::Graveyard)
                        && additional.parts == vec![terms::CastCostPart::discard_land_from_hand(1)])
        ));
    }
}
