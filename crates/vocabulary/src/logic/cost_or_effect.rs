use atomic_delegate_macros::{atomic_delegate, atomic_delegates};
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// An action that is both an effect and a casting cost.
///
/// Written with a card's own verb (`pay(..)`, `sacrifice(..)`, `discard(..)`,
/// `tap(..)`): it becomes an effect where an effect is wanted and a
/// `Cost` where a cost is wanted. An effect that cannot be a cost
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
#[derive(Clone, PartialEq, Eq, Hash, Deref)]
pub struct CostOrEffect {
    #[deref]
    pub(crate) effect: logic::Effect,
    /// The same action read as a cost (118.1): one `logic::Cost`, its parts carrying
    /// what the verb names — a `{T}` on `THIS` is a `Permanent` part, `exile(THIS)` a
    /// `SelfCost` part, crew's tap a `TapOthers` part, craft's materials an
    /// `ExileMaterials` part. A verb form that cannot be a cost (a variable count)
    /// carries `Cost::not_a_cost()`.
    pub(crate) cost: logic::Cost,
    /// `reveal(any_number_of(..))` as an entering choice (702.38a amplify):
    /// reading it as an `EnteringChoice` gives `EnteringChoice::Reveal`.
    pub(crate) entering_reveal: Option<terms::AnyNumberOf>,
    /// `sacrifice(any_number_of(..))` as an entering choice (702.82a/c devour):
    /// reading it as an `EnteringChoice` gives `EnteringChoice::Sacrifice`.
    pub(crate) entering_sacrifice: Option<terms::AnyNumberOf>,
}

impl std::fmt::Debug for CostOrEffect {
    #[atomic_delegate(CostOrEffect, Debug)]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {}
}

impl CostOrEffect {
    #[must_use]
    pub(crate) const fn new(effect: logic::Effect, cost: logic::Cost) -> Self {
        Self {
            effect,
            cost,
            entering_reveal: None,
            entering_sacrifice: None,
        }
    }

    #[must_use]
    pub(crate) fn effect_only(effect: logic::Effect) -> Self {
        Self {
            effect,
            cost: logic::Cost::not_a_cost(),
            entering_reveal: None,
            entering_sacrifice: None,
        }
    }
}

#[rustfmt::skip]
impl From<CostOrEffect> for logic::Effect {
    fn from(action: CostOrEffect) -> Self { action.effect }
}

#[rustfmt::skip]
impl From<CostOrEffect> for logic::Cost {
    fn from(action: CostOrEffect) -> Self { action.cost }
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
    pub fn then<R: Into<logic::Effect>>(self, follow_up: impl FnOnce(logic::Created) -> R) -> logic::Effect { self.effect.then(follow_up) }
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
    pub fn related_to(self, target: impl Into<logic::Target>, designation: terms::Designation) -> logic::Effect { self.effect.related_to(target, designation) }
    #[must_use]
    pub fn if_(self, when: impl Into<logic::Condition>) -> logic::Effect { self.effect.if_(when) }
    #[must_use]
    pub fn with(self, amount: impl Into<terms::CounterAmount>) -> logic::Effect { self.effect.with(amount) }
    #[must_use]
    pub fn face_down(self) -> logic::Effect { self.effect.face_down() }
    #[must_use]
    pub fn becoming(self, designation: terms::Designation) -> logic::Effect {
        self.effect.becoming(designation)
    }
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
    use crate::HAND;
    use crate::card_text::{
        another_creature, any_number_of, at_least, cast_without_paying, creature, discard, draw,
        exile, one, pay, put, sacrifice, tap,
    };
    use crate::cost;
    use crate::logic;
    use crate::terms;
    use crate::terms::MANA_COST;
    use crate::terms::arg_ref::OWNER;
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
        let payment: logic::Cost = action.into();
        assert_eq!(payment.mana, cost![2, U]);
        assert_eq!(payment.parts, Vec::<terms::CostPart>::new());
        let joined = pay(cost![5, U]) & sacrifice(one(creature()));
        let payment: logic::Cost = joined.clone().into();
        assert_eq!(payment.mana, cost![5, U]);
        assert_eq!(
            payment.parts,
            vec![terms::CostPart::Sacrifice {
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
        let tapped: logic::Cost = tap(one(creature())).into();
        assert_eq!(
            tapped.parts,
            vec![terms::CostPart::tap_exactly(1, creature())]
        );
        let discarded: logic::Cost = discard(1).into();
        assert_eq!(discarded.parts, vec![terms::CostPart::discard_from_hand(1)]);
        let exiled: logic::Cost = exile(one(logic::Filter::from_in_zone(GRAVEYARD.of(YOU)))).into();
        assert_eq!(exiled.parts, vec![terms::CostPart::exile_from_graveyard(1)]);
        let zoneless: logic::Cost = exile(one(creature())).into();
        assert_eq!(zoneless, logic::Cost::not_a_cost());
        let returned: logic::Cost = put(one(creature())).into(HAND.of(OWNER)).into();
        assert_eq!(
            returned.parts,
            vec![terms::CostPart::return_to_hand(1, creature())]
        );
        let alternative: terms::Modification =
            (pay(cost![5, U]) & sacrifice(one(creature()))).rather_than(MANA_COST).into();
        assert!(matches!(
            alternative,
            terms::Modification::Cost(ref casting)
                if matches!(&**casting, cost if cost.rather_than.is_some() && (cost.pay.mana == cost![5, U] && cost.pay.parts.len() == 1))
        ));
        let _ = CostOrEffect::effect_only(draw(1));
        let crew: logic::Cost =
            tap(any_number_of(another_creature()).with_total_power(at_least(3))).into();
        assert_eq!(
            crew.tap_others(),
            Some(terms::TapOthers::TotalPower(terms::TotalPower(3)))
        );
        assert_eq!(crew.mana, logic::Mana::default());
        let station: logic::Cost = tap(one(another_creature())).into();
        assert_eq!(station.tap_others(), Some(terms::TapOthers::OneOther));
        let joined_activation: logic::Cost = (pay(cost![2])
            & tap(any_number_of(another_creature()).with_total_power(at_least(1))))
        .into();
        assert_eq!(joined_activation.mana, cost![2]);
        assert_eq!(
            joined_activation.tap_others(),
            Some(terms::TapOthers::TotalPower(terms::TotalPower(1)))
        );
        let sacrificed: logic::Cost = sacrifice(one(creature())).into();
        assert_eq!(
            sacrificed.parts,
            vec![terms::CostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
        assert_eq!(sacrificed.tap_others(), None);
        let one_other: logic::Cost =
            (tap(one(another_creature())) & sacrifice(one(creature()))).into();
        assert_eq!(one_other.tap_others(), Some(terms::TapOthers::OneOther));
        let lone_tap: logic::Cost = terms::TapOthers::OneOther.into();
        assert_eq!(lone_tap.tap_others(), Some(terms::TapOthers::OneOther));
        let lone_self: logic::Cost = sacrifice(THIS).into();
        assert_eq!(lone_self.self_cost(), Some(terms::SelfCost::Sacrifice));
        let free: logic::Cost = cast_without_paying(THIS).into();
        assert_eq!(free.mana, logic::Mana::default());
        assert_eq!(free.parts, Vec::<terms::CostPart>::new());
    }

    #[test]
    fn test_return_to_hand_and_created_objects() {
        let returned_effect: logic::Effect = put(one(creature())).into(HAND.of(OWNER)).into();
        assert!(matches!(
            returned_effect.kind,
            terms::EffectKind::Choose { .. }
        ));
        assert!(matches!(
            returned_effect.then.as_deref().map(|then| &then.kind),
            Some(terms::EffectKind::PutIntoZone { zone, .. }) if *zone == HAND.of(OWNER)
        ));
        let created_sacrifice: logic::Effect = sacrifice(logic::Created).into();
        assert_eq!(
            created_sacrifice.kind,
            terms::EffectKind::SacrificeObjects(terms::ArgRef::Created)
        );
        let created_sacrifice_cost: logic::Cost = sacrifice(logic::Created).into();
        assert_eq!(created_sacrifice_cost, logic::Cost::not_a_cost());
        let created_exile: logic::Effect = exile(logic::Created).into();
        assert_eq!(
            created_exile.kind,
            terms::EffectKind::ExileObjects(terms::ArgRef::Created)
        );
        let created_exile_cost: logic::Cost = exile(logic::Created).into();
        assert_eq!(created_exile_cost, logic::Cost::not_a_cost());
        let revealed_cast: logic::Effect = cast_without_paying(logic::Revealed.chosen()).into();
        assert_eq!(
            revealed_cast.kind,
            terms::EffectKind::CastObjects(terms::ArgRef::RevealedChosen)
        );
    }

    #[test]
    fn test_two_joined_tap_costs_do_not_collapse_into_one() {
        let one_other: logic::Cost =
            (tap(one(another_creature())) & tap(one(another_creature()))).into();
        assert_eq!(
            one_other.parts,
            vec![
                terms::CostPart::TapOthers(terms::TapOthers::OneOther),
                terms::CostPart::TapOthers(terms::TapOthers::OneOther),
            ]
        );
        let same_power: logic::Cost =
            (tap(any_number_of(another_creature()).with_total_power(at_least(3)))
                & tap(any_number_of(another_creature()).with_total_power(at_least(3))))
            .into();
        assert_eq!(
            same_power.parts,
            vec![
                terms::CostPart::TapOthers(terms::TapOthers::TotalPower(terms::TotalPower(3))),
                terms::CostPart::TapOthers(terms::TapOthers::TotalPower(terms::TotalPower(3))),
            ]
        );
        let three_parts: logic::Cost =
            (tap(any_number_of(another_creature()).with_total_power(at_least(3)))
                & tap(any_number_of(another_creature()).with_total_power(at_least(1)))
                & tap(any_number_of(another_creature()).with_total_power(at_least(2))))
            .into();
        assert_eq!(three_parts.parts.len(), 3);
    }
}
