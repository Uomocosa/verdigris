use crate::prelude::*;

/// 702.81a
///
/// Retrace is a static ability that functions while the card with retrace is in a player’s
/// graveyard. “Retrace” means “You may cast this card from your graveyard by discarding a land
/// card as an additional cost to cast it.” Casting a spell using its retrace ability follows the
/// rules for paying additional costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// One static ability, written as the CR writes it: the permission to cast from the graveyard
/// (`THIS.may_be_cast_from(GRAVEYARD)`, a waiver on `events::cast::NOT_IN_HAND` when the spell
/// is in its caster's graveyard, with no instant-or-sorcery limit — 702.81a has none) carries
/// the additional cost tied to that zone (discard a land card, 701.9a). Because the cost is
/// additional (118.8), it stacks on the mana cost or on any alternative cost paid (601.2f:
/// “The total cost is the mana cost or alternative cost …, plus all additional costs”); because
/// it is tied to the graveyard, a cast from hand is not offered it, and declining it on a
/// graveyard cast that paid no alternative cost aborts the cast — the permission to cast from
/// there was this ability's (601.3). Unlike jump-start and flashback there is no second stack
/// ability: nothing replaces the spell leaving the stack, so it goes to its owner's graveyard
/// as usual and can be retraced again.
#[must_use]
pub fn retrace() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.81a/retrace");

fn abilities() -> Vec<terms::Modification> {
    THIS.may_be_cast_from(GRAVEYARD)
        .with(additional_cost(ID).may(terms::CastCostPart::discard_land_from_hand(1)))
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::retrace;

    #[test]
    fn test_usage() {
        let keyword = retrace();
        assert_eq!(keyword.id, terms::KeywordId("702.81a/retrace"));
        assert_eq!(keyword.alternative_cost(), None);
        let additional = keyword.additional_cost().unwrap();
        assert_eq!(additional.id, terms::KeywordId("702.81a/retrace"));
        assert_eq!(additional.mana, logic::Cost::default());
        assert_eq!(additional.from, Some(terms::ZoneName::Graveyard));
        assert_eq!(
            additional.parts,
            vec![terms::CastCostPart::discard_land_from_hand(1)]
        );
    }
}
