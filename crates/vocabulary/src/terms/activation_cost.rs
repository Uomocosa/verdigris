use atomic_delegate_macros::atomic_delegates;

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
