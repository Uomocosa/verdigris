use crate::logic;
use crate::terms;

pub fn with(
    permission: logic::MayCastFrom,
    paid: impl Into<logic::CostExpr>,
) -> Vec<terms::Modification> {
    let paid = paid.into();
    let zone = permission.zone.map(terms::ZoneName::from);
    let cost = logic::Additional {
        id: terms::KeywordId(""),
        mana: paid.mana,
        parts: paid.parts,
        from: zone,
        when: terms::AdditionalCostWhen::Announced,
        repeatable: false,
    };
    let mut modifications: Vec<terms::Modification> = permission.build().into_iter().collect();
    modifications.push(terms::Modification::from(cost));
    modifications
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
