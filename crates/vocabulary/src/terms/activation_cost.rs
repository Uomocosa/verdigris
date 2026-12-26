use atomic_delegate_macros::atomic_delegates;

use crate::card_text;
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
///
/// Known bug: two joined tap costs collapse into one — `tap_others()` reads the first
/// `TapOthers`, so `tap(one(another_creature())) & tap(one(another_creature()))` costs one
/// tap instead of being unpayable (plan decision M1: an action that can't be a cost is never
/// free). Joining two costs that both tap others should be unpayable; see the ignored test
/// `test_two_joined_tap_costs_do_not_collapse_into_one` in `logic/cost_or_effect.rs`.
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

impl From<terms::CostAction> for ActivationCost {
    fn from(action: terms::CostAction) -> Self {
        Self {
            actions: vec![action],
        }
    }
}

impl From<terms::TapOthers> for ActivationCost {
    fn from(tap_others: terms::TapOthers) -> Self {
        Self::from(terms::CostAction::from(tap_others))
    }
}

impl From<terms::PermanentActivation> for ActivationCost {
    fn from(permanent: terms::PermanentActivation) -> Self {
        Self::from(terms::CostAction::from(permanent))
    }
}

impl From<terms::SelfCost> for ActivationCost {
    fn from(self_cost: terms::SelfCost) -> Self {
        Self::from(terms::CostAction::from(self_cost))
    }
}

/// The actions of a cost written with the card's verbs (`pay(..)`, `tap(..)`, …),
/// for `activated(..)`. The mana part is a `Pay` unless it is empty; a tap part
/// that taps one other creature is station's `OneOther` (702.184a); a part with
/// no activation shape (a sacrifice, a discard, the unpayable sentinel) becomes
/// a total-power bound no tap can reach — an unpayable cost (118.3), never a
/// free one. When anything is unpayable, only that mark is returned: `tap_others`
/// reads the first `TapOthers`, so a payable tap part joined with an unpayable
/// part would otherwise read as the payable part alone. `tap_others` is the
/// `tap(..)` reading a total-power bound left on the action: its own tap part is
/// that reading, not a separate action.
fn cost_actions(
    cost: &logic::CostExpr,
    tap_others: Option<terms::TapOthers>,
) -> Vec<terms::CostAction> {
    let mut actions = Vec::new();
    if cost.mana != logic::Cost::default() {
        actions.push(terms::CostAction::Pay(cost.mana));
    }
    let mut unpayable = false;
    for part in &cost.parts {
        match part {
            terms::CastCostPart::Tap {
                count: 1,
                minimum: 1,
                filter,
            } if tap_others.is_none() && *filter == card_text::another_creature() => {
                if !actions.iter().any(|action| matches!(action, terms::CostAction::TapOthers(_))) {
                    actions.push(terms::CostAction::TapOthers(terms::TapOthers::OneOther));
                }
            }
            terms::CastCostPart::Tap { .. } if tap_others.is_some() => {}
            terms::CastCostPart::ReturnToHand { count: 1, filter } => {
                actions.push(terms::CostAction::ReturnToHand(filter.clone()));
            }
            _ => unpayable = true,
        }
    }
    if unpayable {
        return vec![terms::CostAction::TapOthers(terms::TapOthers::TotalPower(
            terms::TotalPower(u32::MAX),
        ))];
    }
    if let Some(tap_others) = tap_others {
        actions.push(terms::CostAction::TapOthers(tap_others));
    }
    if actions.is_empty() {
        actions.push(terms::CostAction::Pay(logic::Cost::default()));
    }
    actions
}

impl From<logic::CostExpr> for ActivationCost {
    fn from(cost: logic::CostExpr) -> Self {
        Self {
            actions: cost_actions(&cost, None),
        }
    }
}

impl From<logic::CostOrEffect> for ActivationCost {
    fn from(action: logic::CostOrEffect) -> Self {
        Self {
            actions: cost_actions(&action.cost, action.tap_others),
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
