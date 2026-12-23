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
/// The cost is carried as keyword data (`terms::AlternativeCost` from the hand) with one
/// `CastCostPart::Sacrifice` part: the permanent is chosen at 601.2e and sacrificed at 601.2h as
/// a `Sacrifice` attempt (701.21a), so it cannot be responded to. Taking the chosen permanent
/// lowers the spell's generic mana by its mana value when the answer is taken (the harmonize
/// shape, 702.180a, in `r601_2h_pay`); a token sacrificed has no mana cost, so it reduces by
/// nothing. No card here reads “was cast with emerge” back, so no such builder is offered yet.
#[must_use]
pub fn emerge(mana: logic::Cost) -> logic::Keyword {
    with_cost_and_filter(ID, mana, creature())
}

/// 702.119b: “[Quality] offering”'s emerge variant ("Emerge from an artifact [cost]") sacrifices
/// a permanent matching `filter` rather than a creature.
#[must_use]
pub fn emerge_from(filter: logic::Filter, mana: logic::Cost) -> logic::Keyword {
    with_cost_and_filter(EMERGE_FROM_ID, mana, filter)
}

const ID: terms::KeywordId = terms::KeywordId("702.119a/emerge");
const EMERGE_FROM_ID: terms::KeywordId = terms::KeywordId("702.119b/emerge-from");

fn with_cost_and_filter(
    id: terms::KeywordId,
    mana: logic::Cost,
    filter: logic::Filter,
) -> logic::Keyword {
    logic::Keyword::from_params(
        id,
        terms::AlternativeCost {
            id,
            mana,
            parts: vec![terms::CastCostPart::Sacrifice { count: 1, filter }],
            condition: None,
            from: terms::ZoneName::Hand,
            to_graveyard_if_not_cast: false,
        },
        |_alternative_cost| Vec::new(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = emerge(cost![5, U]);
        assert_eq!(keyword.id, terms::KeywordId("702.119a/emerge"));
        assert_eq!(keyword.abilities(), Vec::<terms::Modification>::new());
        let card = cards::creature("Wretched Gryff", cost![7], pt!(3, 4)).keyword(keyword);
        assert_eq!(
            card.alternative_cast_cost_from(terms::ZoneName::Hand),
            Some(terms::AlternativeCost {
                id: ID,
                mana: cost![5, U],
                parts: vec![terms::CastCostPart::Sacrifice {
                    count: 1,
                    filter: creature(),
                }],
                condition: None,
                from: terms::ZoneName::Hand,
                to_graveyard_if_not_cast: false,
            })
        );
        let from_artifact = emerge_from(artifact(), cost![2]);
        assert_eq!(from_artifact.id, terms::KeywordId("702.119b/emerge-from"));
        let card = cards::creature("Wretched Gryff", cost![7], pt!(3, 4)).keyword(from_artifact);
        assert_eq!(
            card.alternative_cast_cost_from(terms::ZoneName::Hand)
                .map(|alternative| alternative.parts),
            Some(vec![terms::CastCostPart::Sacrifice {
                count: 1,
                filter: artifact(),
            }])
        );
    }
}
