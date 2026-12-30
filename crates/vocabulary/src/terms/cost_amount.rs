use crate::logic;
use crate::terms;

/// How much a cost increase adds or a cost reduction subtracts (601.2f).
///
/// The amount is a mana cost once, or once per matching object when `per` counts the
/// matches (702.41a).
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct CostAmount {
    pub mana: logic::Mana,
    pub per: Option<terms::Count>,
    /// The reduction is read from the object paid with a named cost instead of
    /// `mana` (702.119a, 702.48a, 702.180a): `paid_with(ID).power()` and kin.
    /// `mana` and `per` are unused then.
    pub paid_with: Option<terms::PaidWithAmount>,
}

#[rustfmt::skip]
impl From<logic::Mana> for CostAmount {
    fn from(mana: logic::Mana) -> Self { Self { mana, per: None, paid_with: None } }
}
