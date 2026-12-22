use crate::logic;
use crate::terms;

/// 702.170a
///
/// Plot is a keyword ability that functions while the card with plot is in a player’s hand.
/// “Plot [cost]” means “Any time you have priority during your main phase while the stack is
/// empty, you may exile this card from your hand and pay [cost]. It becomes a plotted card.”
///
/// # See also
///
/// 702.170d A plotted card’s owner may cast it from exile without paying its mana cost during
/// their main phase while the stack is empty during any turn after the turn in which it became
/// plotted. Casting a spell this way follows the rules for paying alternative costs in rules
/// 601.2b and 601.2f–h. A plotted card may be cast this way even if it doesn’t have the plot
/// ability while in exile.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlotAbility {
    /// The keyword granting this plot ability (702.170a).
    pub id: terms::KeywordId,
    /// 702.170a: “pay [cost]” to exile the card from hand (the special action, 116.2k).
    pub plot_cost: logic::Cost,
    /// 702.170d: cast the plotted card from exile without paying its mana cost.
    pub cast: terms::AlternativeCost,
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::PlotAbility;

    #[test]
    fn test_usage() {
        let ability = PlotAbility {
            id: terms::KeywordId("702.170a/plot"),
            plot_cost: cost![3, U],
            cast: terms::AlternativeCost::mana_only(
                terms::KeywordId("702.170a/plot"),
                logic::Cost::default(),
                terms::ZoneName::Exile,
            ),
        };
        assert_eq!(ability.id, terms::KeywordId("702.170a/plot"));
        assert_eq!(ability.plot_cost, cost![3, U]);
        assert_eq!(ability.cast.from, terms::ZoneName::Exile);
        assert_eq!(ability.cast.mana, logic::Cost::default());
    }
}
