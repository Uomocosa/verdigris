use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// The object chosen to pay the named cost (702.119b, 702.48a, 702.180a).
///
/// Built by `card_text::paid_with(id)` and read inside a cost reduction
/// (`THIS.costs_less(paid_with(ID).power())`): which object it resolves to is the
/// permanent the caster chose for that cost's sacrifice or tap part when paying the
/// total cost, and its instance is stamped by the enclosing keyword
/// (`Keyword::abilities_with_instance`), as its casting cost is. A reduction naming
/// it applies only when that cost was paid and chose an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct PaidWith {
    /// The cost's id (`terms::ActionCost::id`).
    pub id: terms::KeywordId,
    /// Which instance of that cost is read (702.157b). `0` until the enclosing
    /// keyword's abilities are stamped with the instance.
    pub instance: u32,
}

#[atomic_delegates]
impl PaidWith {
    /// “reduced by an amount of generic mana equal to the tapped creature’s power”
    /// (702.180a).
    #[must_use]
    pub fn power(self) -> terms::CostAmount {}

    /// “reduced by an amount of generic mana equal to the sacrificed creature’s mana
    /// value” (702.119a).
    #[must_use]
    pub fn mana_value(self) -> terms::CostAmount {}

    /// “this spell’s total cost is reduced by the sacrificed permanent’s mana cost”
    /// (702.48a).
    #[must_use]
    pub fn mana_cost(self) -> terms::CostAmount {}
}
