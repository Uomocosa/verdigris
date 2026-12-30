use crate::logic;
use crate::terms;

/// A cost repeated a number of times, read when the effect resolves (608.2h).
///
/// 118.12: the action in "[a player] may [do something]. If they don't, [effect]" is a cost,
/// paid when the spell or ability resolves. 702.24a pays "[cost] for each age counter".
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ScaledCost {
    pub cost: logic::Mana,
    pub times: terms::Amount,
}

#[rustfmt::skip]
impl From<logic::Mana> for ScaledCost {
    fn from(cost: logic::Mana) -> Self { Self { cost, times: terms::Amount::Fixed(1) } }
}
