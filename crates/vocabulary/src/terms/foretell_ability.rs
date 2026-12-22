use crate::logic;
use crate::terms;

/// 702.143a
///
/// Foretell is a keyword that functions while the card with foretell is in a player’s hand.
/// Any time a player has priority during their turn, that player may pay {2} and exile a card
/// with foretell from their hand face down. That player may look at that card as long as it
/// remains in exile. They may cast that card after the current turn has ended by paying any
/// foretell cost it has rather than paying that spell’s mana cost. Casting a spell this way
/// follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.143b Exiling a card using its foretell ability is a special action, which doesn’t use
/// the stack. See rule 116, “Special Actions.”
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ForetellAbility {
    /// The keyword granting this foretell ability (702.143a).
    pub id: terms::KeywordId,
    /// 702.143a: “paying any foretell cost it has rather than paying that spell’s mana cost”
    /// to cast the foretold card after the current turn has ended.
    pub foretell_cost: logic::Cost,
    /// 702.143a: cast the foretold card from exile for its foretell cost.
    pub cast: terms::AlternativeCost,
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::ForetellAbility;

    #[test]
    fn test_usage() {
        let ability = ForetellAbility {
            id: terms::KeywordId("702.143a/foretell"),
            foretell_cost: cost![1, U],
            cast: terms::AlternativeCost::mana_only(
                terms::KeywordId("702.143a/foretell"),
                cost![1, U],
                terms::ZoneName::Exile,
            ),
        };
        assert_eq!(ability.id, terms::KeywordId("702.143a/foretell"));
        assert_eq!(ability.foretell_cost, cost![1, U]);
        assert_eq!(ability.cast.from, terms::ZoneName::Exile);
        assert_eq!(ability.cast.mana, cost![1, U]);
        let _ = logic::Cost::default();
    }
}
