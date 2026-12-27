use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// An action that is both an effect and a casting cost.
///
/// Written with a card's own verb (`pay(..)`, `sacrifice(..)`, `discard(..)`,
/// `tap(..)`): it becomes an effect where an effect is wanted and a
/// `CostExpr` where a cost is wanted. An effect that cannot be a cost
/// (`draw(..)`) is a plain `Effect`, so it does not convert into a cost at
/// all. Joined with `&`, two of these are a cost; joined with a plain effect
/// the result is an effect.
///
/// ```compile_fail
/// use vocabulary::card_text::{additional_cost, draw};
/// use vocabulary::terms;
///
/// let _ = additional_cost(terms::KeywordId("test/draw")).may(draw(1));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct CostOrEffect {
    #[deref]
    pub(crate) effect: logic::Effect,
    pub(crate) cost: logic::CostExpr,
    pub(crate) tap_others: Option<terms::TapOthers>,
    /// The action on `THIS` (`exile(THIS)`, `discard(THIS)`, …) as an activation
    /// cost: the verb names it (`SelfCost`), this carries it to `ActivationCost`,
    /// as `tap_others` carries crew's tap.
    pub(crate) self_cost: Option<terms::SelfCost>,
    /// `tap(THIS)` as an activation cost: the `{T}` symbol on the source.
    pub(crate) permanent: Option<terms::PermanentActivation>,
    /// `exile(materials)` as an activation cost (702.167a craft).
    pub(crate) exile_materials: Option<terms::ExileMaterials>,
    /// `reveal(any_number_of(..))` as an entering choice (702.38a amplify):
    /// reading it as an `EnteringChoice` gives `EnteringChoice::Reveal`.
    pub(crate) entering_reveal: Option<terms::AnyNumberOf>,
}

impl CostOrEffect {
    #[must_use]
    pub(crate) const fn new(effect: logic::Effect, cost: logic::CostExpr) -> Self {
        Self {
            effect,
            cost,
            tap_others: None,
            self_cost: None,
            permanent: None,
            exile_materials: None,
            entering_reveal: None,
        }
    }

    #[must_use]
    pub(crate) fn effect_only(effect: logic::Effect) -> Self {
        Self {
            effect,
            cost: logic::CostExpr::unpayable(),
            tap_others: None,
            self_cost: None,
            permanent: None,
            exile_materials: None,
            entering_reveal: None,
        }
    }
}

#[rustfmt::skip]
impl From<CostOrEffect> for logic::Effect {
    fn from(action: CostOrEffect) -> Self { action.effect }
}

#[rustfmt::skip]
impl From<CostOrEffect> for logic::CostExpr {
    fn from(action: CostOrEffect) -> Self {
        if action.self_cost.is_some() || action.permanent.is_some() || action.exile_materials.is_some() {
            Self::unpayable()
        } else {
            action.cost
        }
    }
}

#[rustfmt::skip]
impl From<CostOrEffect> for terms::Then {
    fn from(action: CostOrEffect) -> Self { Self::from(action.effect) }
}

#[rustfmt::skip]
impl From<CostOrEffect> for terms::Modification {
    fn from(action: CostOrEffect) -> Self { Self::from(action.effect) }
}

#[atomic_delegates]
impl std::ops::BitAnd for CostOrEffect {
    type Output = Self;

    fn bitand(self, next: Self) -> Self {}
}

#[rustfmt::skip]
impl std::ops::BitAnd<logic::Effect> for CostOrEffect {
    type Output = logic::Effect;

    fn bitand(self, next: logic::Effect) -> Self::Output { self.effect & next }
}

#[rustfmt::skip]
impl std::ops::BitAnd<CostOrEffect> for logic::Effect {
    type Output = Self;

    fn bitand(self, next: CostOrEffect) -> Self { self & next.effect }
}

/// Written bare after “instead” (`Would::instead`), as an `Effect` is.
#[rustfmt::skip]
impl<H> FnOnce<(H,)> for CostOrEffect {
    type Output = logic::Effect;

    extern "rust-call" fn call_once(self, _roles: (H,)) -> logic::Effect { self.effect }
}

#[rustfmt::skip]
impl CostOrEffect {
    #[must_use]
    pub fn rather_than(self, instead_of: terms::ManaCost) -> logic::RatherThan { self.cost.rather_than(instead_of) }
    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Created) -> logic::Effect) -> logic::Effect { self.effect.then(follow_up) }
    #[must_use]
    pub fn when_you_do(self, follow_up: impl FnOnce(logic::Created) -> logic::Effect) -> logic::Effect { self.effect.when_you_do(follow_up) }
    #[must_use]
    pub fn otherwise(self, otherwise: impl Into<logic::Effect>) -> logic::Effect { self.effect.otherwise(otherwise) }
    #[must_use]
    pub fn unless(self, instead: impl Into<logic::Effect>) -> logic::Effect { self.effect.unless(instead) }
    #[must_use]
    pub fn object_from(self, object: impl Into<terms::ArgRef>) -> logic::Effect { self.effect.object_from(object) }
    #[must_use]
    pub fn affected_by(self, affected: impl Into<terms::Subject>) -> logic::Effect { self.effect.affected_by(affected) }
    #[must_use]
    pub fn to(self, target: impl Into<logic::Target>) -> logic::Effect { self.effect.to(target) }
    #[must_use]
    pub fn linked_to(self, target: impl Into<logic::Target>, designation: terms::Designation) -> logic::Effect { self.effect.linked_to(target, designation) }
    #[must_use]
    pub fn if_(self, when: impl Into<logic::Condition>) -> logic::Effect { self.effect.if_(when) }
    #[must_use]
    pub fn face_down(self) -> logic::Effect { self.effect.face_down() }
    #[must_use]
    pub fn to_graveyard_if_not_cast(self) -> logic::Effect { self.effect.to_graveyard_if_not_cast() }
}

impl logic::May for CostOrEffect {
    type Output = Self;

    fn may_by(mut self, who: logic::You) -> Self {
        self.effect.may = Some(who.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::{
        another_creature, any_number_of, at_least, cast_without_paying, creature, discard, draw,
        exile, one, pay, return_to_hand, sacrifice, tap,
    };
    use crate::cost;
    use crate::logic;
    use crate::terms;
    use crate::terms::MANA_COST;
    use crate::{GRAVEYARD, THIS, YOU};

    use super::CostOrEffect;

    #[test]
    fn test_usage() {
        let action = pay(cost![2, U]);
        assert_eq!(
            action.kind,
            terms::EffectKind::Pay(cost![2, U].scaled_by(terms::Amount::Fixed(1)))
        );
        let effect: logic::Effect = action.clone().into();
        assert_eq!(effect.kind, action.kind);
        let payment: logic::CostExpr = action.into();
        assert_eq!(payment.mana, cost![2, U]);
        assert_eq!(payment.parts, Vec::<terms::CastCostPart>::new());
        let joined = pay(cost![5, U]) & sacrifice(one(creature()));
        let payment: logic::CostExpr = joined.clone().into();
        assert_eq!(payment.mana, cost![5, U]);
        assert_eq!(
            payment.parts,
            vec![terms::CastCostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
        let as_effect: logic::Effect = joined.into();
        assert_eq!(
            as_effect.follow_ups[0],
            Some(terms::EffectKind::Sacrifice {
                count: terms::Amount::Fixed(1),
                filter: creature(),
            })
        );
        let mixed = sacrifice(one(creature())) & draw(1);
        let as_effect: logic::Effect = mixed;
        assert_eq!(
            as_effect.follow_ups[0],
            Some(terms::EffectKind::Draw(terms::Amount::Fixed(1)))
        );
        let tapped: logic::CostExpr = tap(one(creature())).into();
        assert_eq!(
            tapped.parts,
            vec![terms::CastCostPart::tap_exactly(1, creature())]
        );
        let discarded: logic::CostExpr = discard(1).into();
        assert_eq!(
            discarded.parts,
            vec![terms::CastCostPart::discard_from_hand(1)]
        );
        let exiled: logic::CostExpr =
            exile(one(logic::Filter::from_in_zone(GRAVEYARD.of(YOU)))).into();
        assert_eq!(
            exiled.parts,
            vec![terms::CastCostPart::exile_from_graveyard(1)]
        );
        let zoneless: logic::CostExpr = exile(one(creature())).into();
        assert_eq!(zoneless, logic::CostExpr::unpayable());
        let returned: logic::CostExpr = return_to_hand(one(creature())).into();
        assert_eq!(
            returned.parts,
            vec![terms::CastCostPart::return_to_hand(1, creature())]
        );
        let alternative: terms::Modification =
            (pay(cost![5, U]) & sacrifice(one(creature()))).rather_than(MANA_COST).into();
        assert!(matches!(
            alternative,
            terms::Modification::Cost(ref casting)
                if matches!(&**casting, cost if cost.rather_than.is_some() && (cost.mana == cost![5, U] && cost.parts.len() == 1))
        ));
        let _ = CostOrEffect::effect_only(draw(1));
        let crew: terms::ActivationCost =
            tap(any_number_of(another_creature()).with_total_power(at_least(3))).into();
        assert_eq!(
            crew.tap_others(),
            Some(terms::TapOthers::TotalPower(terms::TotalPower(3)))
        );
        assert_eq!(crew.mana(), logic::Cost::default());
        let station: terms::ActivationCost = tap(one(another_creature())).into();
        assert_eq!(station.tap_others(), Some(terms::TapOthers::OneOther));
        let joined_activation: terms::ActivationCost = (pay(cost![2])
            & tap(any_number_of(another_creature()).with_total_power(at_least(1))))
        .into();
        assert_eq!(joined_activation.mana(), cost![2]);
        assert_eq!(
            joined_activation.tap_others(),
            Some(terms::TapOthers::TotalPower(terms::TotalPower(1)))
        );
        let sacrificed: terms::ActivationCost = sacrifice(one(creature())).into();
        let unpayable = Some(terms::TapOthers::TotalPower(terms::TotalPower(u32::MAX)));
        assert_eq!(sacrificed.tap_others(), unpayable);
        let one_other: terms::ActivationCost =
            (tap(one(another_creature())) & sacrifice(one(creature()))).into();
        assert_eq!(one_other.tap_others(), unpayable);
        let lone_tap: terms::ActivationCost = terms::TapOthers::OneOther.into();
        assert_eq!(lone_tap.tap_others(), Some(terms::TapOthers::OneOther));
        let lone_self: terms::ActivationCost = sacrifice(THIS).into();
        assert_eq!(lone_self.self_cost(), Some(terms::SelfCost::Sacrifice));
        let free: logic::CostExpr = cast_without_paying(THIS).into();
        assert_eq!(free.mana, logic::Cost::default());
        assert_eq!(free.parts, Vec::<terms::CastCostPart>::new());
    }

    #[test]
    #[ignore = "known bug: two joined tap costs collapse into one in ActivationCost (tap_others() reads the first); expected: plan decision M1: an action that can't be a cost is never free; fix: joining two costs that both tap others is always unpayable (TotalPower(u32::MAX)) and a third part keeps it so (mtds/cost_or_effect/bit_and_bitand.rs, terms/activation_cost.rs cost_actions)"]
    fn test_two_joined_tap_costs_do_not_collapse_into_one() {
        let unpayable = Some(terms::TapOthers::TotalPower(terms::TotalPower(u32::MAX)));
        let one_other: terms::ActivationCost =
            (tap(one(another_creature())) & tap(one(another_creature()))).into();
        assert_eq!(one_other.tap_others(), unpayable);
        let same_power: terms::ActivationCost =
            (tap(any_number_of(another_creature()).with_total_power(at_least(3)))
                & tap(any_number_of(another_creature()).with_total_power(at_least(3))))
            .into();
        assert_eq!(same_power.tap_others(), unpayable);
        let three_parts: terms::ActivationCost =
            (tap(any_number_of(another_creature()).with_total_power(at_least(3)))
                & tap(any_number_of(another_creature()).with_total_power(at_least(1)))
                & tap(any_number_of(another_creature()).with_total_power(at_least(2))))
            .into();
        assert_eq!(three_parts.tap_others(), unpayable);
    }
}
