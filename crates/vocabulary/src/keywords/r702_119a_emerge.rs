use crate::prelude::*;

/// 702.119a
///
/// Emerge represents two static abilities that function while the spell with emerge is on the
/// stack. “Emerge [cost]” means “You may cast this spell by paying [cost] and sacrificing a
/// creature rather than paying its mana cost” and “If you chose to pay this spell’s emerge cost,
/// its total cost is reduced by an amount of generic mana equal to the sacrificed creature’s mana
/// value.” Casting a spell using its emerge ability follows the rules for paying alternative
/// costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.119b Emerge from [quality] is a variant of emerge. “Emerge from [quality] [cost]” means
/// “You may cast this spell by paying [cost] and sacrificing a [quality] permanent rather than
/// paying its mana cost” and “If you pay this spell’s emerge cost, its total cost is reduced by an
/// amount of generic mana equal to the sacrificed permanent’s mana value.”
///
/// 702.119c You choose which permanent to sacrifice as you choose to pay a spell’s emerge cost
/// (see rule 601.2b), and you sacrifice that permanent as you pay the total cost (see rule
/// 601.2h).
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::Cost` from the hand) with one
/// `CostPart::Sacrifice` part: the permanent is chosen at 601.2e and sacrificed at 601.2h as
/// a `Sacrifice` attempt (701.21a), so it cannot be responded to. Because it is an ability, the
/// casting rules read it as layered (613.1f), so a granted emerge is offered like a printed one.
/// Taking the chosen permanent
/// lowers the spell's generic mana by its mana value when the answer is taken (the harmonize
/// shape, 702.180a, in `r601_2h_pay`): the amount is the sacrificed permanent's mana value
/// (202.3). A token that copies a card acquires the copied mana cost (707.2), so sacrificing
/// it reduces by the copied card's mana value; that case is recorded as a known bug in
/// `r601_2h_pay` (the token's definition cost is read as {0} there). No card here reads “was
/// cast with emerge” back, so no such builder is offered yet.
#[keyword("702.119a/emerge")]
pub fn emerge(mana: logic::Mana) -> logic::Keyword {
    YOU.may(pay(mana) & sacrifice(one(creature()))).rather_than(MANA_COST)
}

const EMERGE_FROM_ID: terms::KeywordId = terms::KeywordId("702.119b/emerge-from");

/// 702.119b Emerge from [quality] is a variant of emerge. “Emerge from [quality] [cost]” means
/// “You may cast this spell by paying [cost] and sacrificing a [quality] permanent rather than
/// paying its mana cost” and “If you pay this spell’s emerge cost, its total cost is reduced by an
/// amount of generic mana equal to the sacrificed permanent’s mana value.”
#[keyword(EMERGE_FROM_ID)]
pub fn emerge_from(filter: logic::Filter, mana: logic::Mana) -> logic::Keyword {
    YOU.may(pay(mana) & sacrifice(one(filter))).rather_than(MANA_COST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = emerge(cost![5, U]);
        assert_eq!(keyword.id, terms::KeywordId("702.119a/emerge"));
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::ActionCost {
                form: terms::CastFormKind::Alternative,
                id: ID,
                instance: 0,
                pay: logic::Cost {
                    mana: cost![5, U],
                    parts: vec![terms::CostPart::Sacrifice {
                        count: 1,
                        filter: creature(),
                    }],
                },
                condition: None,
                from: Some(terms::ZoneName::Hand),
                listed: None,
                turn_up_cost: None,
                target: None,
                to_graveyard_if_not_cast: false,
                rather_than: Some(terms::MANA_COST),
                when: terms::AdditionalCostWhen::Announced,
                repeatable: false,
            })
        );
        let card = cards::creature("Wretched Gryff", cost![7], pt!(3, 4)).keyword(keyword);
        assert_eq!(
            card.alternative_cast_cost_from(terms::ZoneName::Hand),
            Some(terms::ActionCost {
                form: terms::CastFormKind::Alternative,
                id: ID,
                instance: 0,
                pay: logic::Cost {
                    mana: cost![5, U],
                    parts: vec![terms::CostPart::Sacrifice {
                        count: 1,
                        filter: creature(),
                    }],
                },
                condition: None,
                from: Some(terms::ZoneName::Hand),
                listed: None,
                turn_up_cost: None,
                target: None,
                to_graveyard_if_not_cast: false,
                rather_than: Some(terms::MANA_COST),
                when: terms::AdditionalCostWhen::Announced,
                repeatable: false,
            })
        );
        let from_artifact = emerge_from(artifact(), cost![2]);
        assert_eq!(from_artifact.id, terms::KeywordId("702.119b/emerge-from"));
        let card = cards::creature("Wretched Gryff", cost![7], pt!(3, 4)).keyword(from_artifact);
        assert_eq!(
            card.alternative_cast_cost_from(terms::ZoneName::Hand)
                .map(|alternative| alternative.pay.parts),
            Some(vec![terms::CostPart::Sacrifice {
                count: 1,
                filter: artifact(),
            }])
        );
    }
}
