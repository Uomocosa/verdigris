use crate::logic;
use crate::logic::value_rule::ValueRule;
use crate::terms;

/// 402.2.
///
/// Each player has a maximum hand size, which is normally seven cards. A player may have any number
/// of cards in their hand, but as part of their cleanup step, the player must discard excess cards
/// down to the maximum hand size.
pub struct MaximumHandSize;

#[rustfmt::skip]
impl ValueRule for MaximumHandSize {
    const ID: terms::RuleId = terms::RuleId("402.2/maximum-hand-size");
    fn default() -> logic::Limit { logic::Limit::At(7) }
}
