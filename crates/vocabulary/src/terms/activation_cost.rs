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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActivationCost {
    pub mana: logic::Cost,
    pub permanent: Option<terms::PermanentActivation>,
    pub self_cost: Option<terms::SelfCost>,
    /// Tap other untapped creatures you control (702.122a crew and 702.171a saddle tap any
    /// number with a total power; 702.184a station taps exactly one). Not a {T}/{Q} symbol on
    /// the source, so `permanent` stays `None`.
    pub tap_others: Option<terms::TapOthers>,
    /// Return one permanent matching this filter to its owner’s hand as part of
    /// the cost (702.49a ninjutsu: “Return an unblocked attacking creature you
    /// control to its owner’s hand”). The activator chooses the permanent while
    /// activating (602.2, like `tap_others`); it is returned when the cost is
    /// paid (601.2h, applied to activations by 602.2b).
    pub return_to_hand: Option<logic::Filter>,
    /// Exile the materials from among permanents the activator controls and/or cards in the
    /// activator's graveyard (702.167a craft). The activator chooses the materials while
    /// activating (602.2); they are exiled when the cost is paid (601.2h, applied to
    /// activations by 602.2b), together with `self_cost`'s exile of the source itself.
    pub exile_materials: Option<terms::ExileMaterials>,
}

impl From<logic::Cost> for ActivationCost {
    fn from(mana: logic::Cost) -> Self {
        Self {
            mana,
            permanent: None,
            self_cost: None,
            tap_others: None,
            return_to_hand: None,
            exile_materials: None,
        }
    }
}
