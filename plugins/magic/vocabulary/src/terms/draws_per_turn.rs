use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

/// 121.2b
///
/// Some effects say that a player can’t draw more than one card each turn. Such an effect applies
/// to individual card draws. Instructions to draw multiple cards may still be partially carried
/// out. However, if an effect offers the player a choice to draw multiple cards, the affected
/// player can’t choose to do so. Similarly, the player can’t pay a cost that includes drawing
/// multiple cards.
pub struct DrawsPerTurn;

#[rustfmt::skip]
impl ValueRule for DrawsPerTurn {
    const ID: terms::RuleId = terms::RuleId("121.2b/draws-per-turn");
    fn default() -> logic::Limit { logic::Limit::NoMaximum }
}
