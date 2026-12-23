use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// 118.1.
///
/// A cost is an action or payment necessary to take another action or to stop another action
/// from taking place. To pay a cost, a player carries out the instructions specified by the spell,
/// ability, or effect that contains that cost.
///
/// # See also
///
/// 601.2h The player pays the total cost. First, they pay all costs that don’t involve random
/// elements or moving objects from the library to a public zone, in any order. Then they pay all
/// remaining costs in any order. Partial payments are not allowed. Unpayable costs can’t be paid.
///
/// # Notes
///
/// One action of an activation cost (`ActivationCost` lists them). The actions are written in an
/// order that does not matter (601.2h, “in any order”).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CostAction {
    /// The mana part: “{2}{R}”.
    Pay(logic::Cost),
    /// `{T}` or `{Q}` on the source, as a cost action (see `PermanentActivation`).
    Permanent(terms::PermanentActivation),
    /// Discard, exile, reveal or sacrifice this card or permanent as part of the cost.
    SelfCost(terms::SelfCost),
    /// Tap other untapped creatures you control (702.122a crew and 702.171a saddle tap any
    /// number with a total power; 702.184a station taps exactly one). Not a {T}/{Q} symbol on
    /// the source, so it is not a `Permanent` action.
    TapOthers(terms::TapOthers),
    /// Return one permanent matching this filter to its owner’s hand as part of the cost
    /// (702.49a ninjutsu: “Return an unblocked attacking creature you control to its owner’s
    /// hand”). The activator chooses the permanent while activating (602.2, like `TapOthers`); it
    /// is returned when the cost is paid (601.2h, applied to activations by 602.2b).
    ReturnToHand(logic::Filter),
    /// Exile the materials from among permanents the activator controls and/or cards in the
    /// activator's graveyard (702.167a craft). The activator chooses the materials while
    /// activating (602.2); they are exiled when the cost is paid (601.2h, applied to
    /// activations by 602.2b).
    ExileMaterials(terms::ExileMaterials),
}

/// The card words that become one cost action convert with `From`: the mana cost itself
/// (`cost`), `reveal_this()`, `tap_this()`, `exile_this()`, `sacrifice_this()`, `tap_others`.
/// `ReturnToHand` and `ExileMaterials` have no card word yet and are written as variants.
impl From<logic::Cost> for CostAction {
    fn from(cost: logic::Cost) -> Self {
        Self::Pay(cost)
    }
}

impl From<terms::PermanentActivation> for CostAction {
    fn from(permanent: terms::PermanentActivation) -> Self {
        Self::Permanent(permanent)
    }
}

impl From<terms::SelfCost> for CostAction {
    fn from(self_cost: terms::SelfCost) -> Self {
        Self::SelfCost(self_cost)
    }
}

impl From<terms::TapOthers> for CostAction {
    fn from(tap_others: terms::TapOthers) -> Self {
        Self::TapOthers(tap_others)
    }
}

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
///
/// # Notes
///
/// The actions are listed in the order they are written (see `CostAction`). Read them with the
/// accessors (`mana()`, `permanent()`, …), which return the first action of each kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActivationCost {
    pub actions: Vec<terms::CostAction>,
}

impl From<logic::Cost> for ActivationCost {
    fn from(mana: logic::Cost) -> Self {
        Self {
            actions: vec![terms::CostAction::Pay(mana)],
        }
    }
}

impl<const N: usize> From<[terms::CostAction; N]> for ActivationCost {
    fn from(actions: [terms::CostAction; N]) -> Self {
        Self {
            actions: actions.into(),
        }
    }
}

impl<A, B> From<(A, B)> for ActivationCost
where
    A: Into<terms::CostAction>,
    B: Into<terms::CostAction>,
{
    fn from((a, b): (A, B)) -> Self {
        Self {
            actions: vec![a.into(), b.into()],
        }
    }
}

impl<A, B, C> From<(A, B, C)> for ActivationCost
where
    A: Into<terms::CostAction>,
    B: Into<terms::CostAction>,
    C: Into<terms::CostAction>,
{
    fn from((a, b, c): (A, B, C)) -> Self {
        Self {
            actions: vec![a.into(), b.into(), c.into()],
        }
    }
}

#[atomic_delegates]
impl ActivationCost {
    /// The mana part of the cost; the default (no mana) when there is no `Pay` action.
    #[must_use]
    pub fn mana(&self) -> logic::Cost {}

    #[must_use]
    pub fn permanent(&self) -> Option<terms::PermanentActivation> {}

    #[must_use]
    pub fn self_cost(&self) -> Option<terms::SelfCost> {}

    #[must_use]
    pub fn tap_others(&self) -> Option<terms::TapOthers> {}

    #[must_use]
    pub fn return_to_hand(&self) -> Option<logic::Filter> {}

    #[must_use]
    pub fn exile_materials(&self) -> Option<terms::ExileMaterials> {}
}
