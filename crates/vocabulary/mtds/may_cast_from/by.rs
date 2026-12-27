use crate::logic;
use crate::terms;

pub fn by(permission: logic::MayCastFrom, cost: logic::RatherThan) -> terms::Modification {
    let condition = match (permission.when, cost.condition) {
        (Some(permission_when), Some(cost_condition)) => Some(permission_when & cost_condition),
        (Some(permission_when), None) => Some(permission_when),
        (None, Some(cost_condition)) => Some(cost_condition),
        (None, None) => None,
    };
    terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
        terms::AlternativeCost {
            id: terms::KeywordId(""),
            instance: 0,
            mana: cost.mana,
            parts: cost.parts,
            condition,
            from: permission.zone.map_or(cost.from, terms::ZoneName::from),
            form: if permission.form == terms::CastFormKind::Alternative {
                cost.form
            } else {
                permission.form
            },
            listed: permission.listed,
            turn_up_cost: None,
            target: cost.target,
            to_graveyard_if_not_cast: false,
        },
    ))))
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::THIS;
    use crate::card_text::{card_type, discard, one, pay};
    use crate::cost;
    use crate::terms::MANA_COST;
    use crate::{LAND, logic, terms};

    use super::by;

    #[test]
    fn test_usage() {
        let plain = by(
            THIS.may_be_cast_from(GRAVEYARD),
            pay(cost![2, U]).rather_than(MANA_COST),
        );
        assert_eq!(
            plain,
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                terms::AlternativeCost {
                    form: terms::CastFormKind::Alternative,
                    id: terms::KeywordId(""),
                    instance: 0,
                    mana: cost![2, U],
                    parts: Vec::new(),
                    condition: None,
                    from: terms::ZoneName::Graveyard,
                    listed: None,
                    turn_up_cost: None,
                    target: None,
                    to_graveyard_if_not_cast: false,
                }
            ))))
        );
        let conditional = by(
            THIS.may_be_cast_from(GRAVEYARD).if_(logic::Condition::True),
            pay(cost![2, U]).rather_than(MANA_COST),
        );
        assert!(matches!(
            conditional,
            terms::Modification::CastingCost(ref casting)
                if matches!(&**casting, terms::CastingCost::Alternative(alternative)
                    if alternative.condition == Some(logic::Condition::True)
                        && alternative.from == terms::ZoneName::Graveyard)
        ));
        let land = card_type(LAND);
        let discarded = THIS
            .may_be_cast_from(GRAVEYARD)
            .by(pay(cost![1, R]).rather_than(MANA_COST).with(discard(one(land))));
        assert!(matches!(
            discarded,
            terms::Modification::CastingCost(ref casting)
                if matches!(&**casting, terms::CastingCost::Alternative(alternative)
                    if alternative.parts == [terms::CastCostPart::discard_land_from_hand(1)])
        ));
    }
}
