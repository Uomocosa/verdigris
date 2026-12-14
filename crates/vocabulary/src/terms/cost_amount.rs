use crate::logic;
use crate::terms;

/// How much a cost increase adds or a cost reduction subtracts (601.2f).
///
/// The amount is a mana cost once, or once per matching object when `per` counts the
/// matches (702.41a).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CostAmount {
    pub mana: logic::Cost,
    pub per: Option<terms::Count>,
}

#[rustfmt::skip]
impl From<logic::Cost> for CostAmount {
    fn from(mana: logic::Cost) -> Self { Self { mana, per: None } }
}
