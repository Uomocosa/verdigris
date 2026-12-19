use crate::logic;
use crate::terms;

/// 118.1.
///
/// A cost is an action or payment necessary to take another action or to stop another action from
/// taking place. To pay a cost, a player carries out the instructions specified by the spell,
/// ability, or effect that contains that cost.
///
/// # See also
///
/// 602.1a The activation cost is everything before the colon (:). An ability’s activation cost
/// must be paid by the player who is activating it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActivationCost {
    pub mana: logic::Cost,
    pub permanent: Option<terms::PermanentActivation>,
    pub self_cost: Option<terms::SelfCost>,
    /// Tap any number of other untapped creatures you control with at least this
    /// total power (702.122a crew, 702.171a saddle). Not a {T}/{Q} symbol on the
    /// source, so `permanent` stays `None`.
    pub tap_others: Option<terms::TotalPower>,
}

impl From<logic::Cost> for ActivationCost {
    fn from(mana: logic::Cost) -> Self {
        Self {
            mana,
            permanent: None,
            self_cost: None,
            tap_others: None,
        }
    }
}
