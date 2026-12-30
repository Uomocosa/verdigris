use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// What is paid, for casting and activating alike: one cost.
///
/// 118.1. A cost is an action or payment necessary to take another action or to stop another action
/// from taking place. To pay a cost, a player carries out the instructions specified by the
/// spell, ability, or effect that contains that cost.
///
/// What is paid is one type, whatever pays for it: casting a spell (601.2f–h) and activating
/// an ability (602.2b: “The remainder of the process for activating an ability is identical to
/// the process for casting a spell”) both hold this `Cost`: a mana part (`logic::Mana`) and a
/// list of other parts (`terms::CostPart`), written with the card's own verbs (`pay(..)`,
/// `sacrifice(..)`, `tap(..)`, `discard(1)`) and joined with `&`. The verbs return a
/// `CostOrEffect`, which becomes this where a cost is wanted. This is its own type, not an
/// effect: an effect that cannot be a cost (`draw(..)`) does not convert into it at all. A
/// `terms::CostPart` also converts into it, for parts that arrive as data (escape's parts,
/// 702.138a).
///
/// ```compile_fail
/// use magic_vocabulary::card_text::{additional_cost, draw};
/// use magic_vocabulary::terms;
///
/// let _ = additional_cost(terms::KeywordId("test/draw")).may(draw(1));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub struct Cost {
    pub mana: logic::Mana,
    pub parts: Vec<terms::CostPart>,
}

impl Cost {
    /// A cost no game can pay: the stand-in for an action written as a verb whose form
    /// cannot be a cost (a variable count, a named object other than this one; 118.3: “A
    /// player can’t pay a cost without having the necessary resources to pay it fully”).
    /// It is a sacrifice no permanent satisfies, so paying it always refuses — in casting
    /// the ask finds no candidate, in activating the part is not one an activation pays —
    /// and it is never a free cost. It is the one place a verb that cannot be a cost is
    /// still given a `Cost` shape; making the builders return a `Result` instead would put
    /// an `Option<Cost>` on `ActivatedAbility` and `terms::ActionCost` and on every reader
    /// of theirs in the engine.
    #[must_use]
    pub fn not_a_cost() -> Self {
        Self {
            mana: logic::Mana::default(),
            parts: vec![Self::unpayable_part()],
        }
    }

    /// True when one part is [`Cost::unpayable_part`]: a verb form that cannot be a
    /// cost was placed where a cost is wanted (118.3), so this cost can never be paid.
    /// No keyword or card definition may carry one.
    #[must_use]
    pub fn has_unpayable_part(&self) -> bool {
        let unpayable = Self::unpayable_part();
        self.parts.contains(&unpayable)
    }
}

#[rustfmt::skip]
impl logic::May for Cost {
    type Output = Self;

    fn may_by(self, _who: logic::You) -> Self { self }
}

impl From<logic::Mana> for Cost {
    fn from(mana: logic::Mana) -> Self {
        Self {
            mana,
            parts: Vec::new(),
        }
    }
}

impl From<terms::CostPart> for Cost {
    fn from(part: terms::CostPart) -> Self {
        Self {
            mana: logic::Mana::default(),
            parts: vec![part],
        }
    }
}

impl From<terms::PermanentActivation> for Cost {
    fn from(permanent: terms::PermanentActivation) -> Self {
        Self::from(terms::CostPart::from(permanent))
    }
}

impl From<terms::SelfCost> for Cost {
    fn from(self_cost: terms::SelfCost) -> Self {
        Self::from(terms::CostPart::from(self_cost))
    }
}

impl From<terms::TapOthers> for Cost {
    fn from(tap_others: terms::TapOthers) -> Self {
        Self::from(terms::CostPart::from(tap_others))
    }
}

impl From<terms::ExileMaterials> for Cost {
    fn from(materials: terms::ExileMaterials) -> Self {
        Self::from(terms::CostPart::from(materials))
    }
}

#[atomic_delegates]
impl std::ops::BitAnd for Cost {
    type Output = Self;

    fn bitand(self, next: Self) -> Self {}
}

#[atomic_delegates]
impl std::ops::BitAnd<logic::CostOrEffect> for Cost {
    type Output = Self;

    fn bitand(self, action: logic::CostOrEffect) -> Self {}
}

#[atomic_delegates]
impl Cost {
    /// “You may [cost] rather than pay this spell’s mana cost” (118.9): the cost becomes an
    /// alternative casting cost, finished by `.from(..)`, `.with(..)` or `.if_(..)`.
    #[must_use]
    pub fn rather_than(self, instead_of: terms::ManaCost) -> logic::RatherThan {}

    /// The one part of [`Cost::not_a_cost`]: a sacrifice no permanent satisfies, so a
    /// choice asking for it (118.3: “A player can’t pay a cost without having the
    /// necessary resources to pay it fully”) finds no candidate. This is the one place
    /// “matches nothing” is written; readers that need an unpayable part take it from
    /// here instead of writing their own.
    #[must_use]
    pub fn unpayable_part() -> terms::CostPart {}

    /// `{T}` or `{Q}` on the source, when this cost carries one: the first `Permanent` part.
    #[must_use]
    pub fn permanent(&self) -> Option<terms::PermanentActivation> {}

    /// This cost is `{T}` on the source, and nothing else except sacrificing
    /// the source itself: the only costs a mana ability activated by 605.3a
    /// pays ({T} alone, or a Treasure's {T} and sacrifice this).
    #[must_use]
    pub fn tap_and_maybe_sacrifice_this(&self) -> bool {}

    /// Every part is one an activation pays, at most one of each kind (602.2b:
    /// “The remainder of the process for activating an ability is identical to
    /// the process for casting a spell listed in rules 601.2b–i”): `{T}`/`{Q}`
    /// on the source, this card, tap others, one return to hand and craft
    /// materials, besides any mana.
    #[must_use]
    pub fn activation_parts_payable(&self) -> bool {}

    /// Discard, exile, reveal or sacrifice this object, when this cost carries one: the
    /// first `SelfCost` part.
    #[must_use]
    pub fn self_cost(&self) -> Option<terms::SelfCost> {}

    /// Tap other creatures as part of this cost, when this cost carries one: a `TapOthers`
    /// part (702.122a crew, 702.171a saddle, 702.184a station; the `tap` builder turns
    /// exactly one other creature into `TapOthers::OneOther`).
    #[must_use]
    pub fn tap_others(&self) -> Option<terms::TapOthers> {}

    /// Return a permanent to its owner's hand as part of this cost (702.49a ninjutsu), when
    /// this cost carries one: the filter of the first `ReturnToHand` part. An activation
    /// pays exactly one such return; the part's count still says how many a casting pays.
    #[must_use]
    pub fn return_to_hand(&self) -> Option<logic::Filter> {}

    /// Exile materials as part of this cost (702.167a craft), when this cost carries one:
    /// the first `ExileMaterials` part.
    #[must_use]
    pub fn exile_materials(&self) -> Option<terms::ExileMaterials> {}
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::LAND;
    use crate::card_text::{card_type, creature, discard, one, pay, sacrifice, tap, up_to};
    use crate::cost;
    use crate::logic;
    use crate::terms;
    use crate::terms::MANA_COST;

    use super::Cost;

    #[test]
    fn test_usage() {
        let mana_only: Cost = pay(cost![2, U]).into();
        assert_eq!(mana_only.mana, cost![2, U]);
        assert_eq!(mana_only.parts, Vec::<terms::CostPart>::new());
        let joined: Cost = (pay(cost![5, U]) & sacrifice(one(creature()))).into();
        assert_eq!(joined.mana, cost![5, U]);
        assert_eq!(
            joined.parts,
            vec![terms::CostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
        let two_mana: Cost = (pay(cost![1]) & pay(cost![U])).into();
        assert_eq!(
            two_mana.mana,
            cost![1, U],
            "joined payments add up (601.2f)"
        );
        assert_eq!(
            Cost::from(terms::CostPart::tap_exactly(1, creature())).parts,
            vec![terms::CostPart::tap_exactly(1, creature())]
        );
        assert_eq!(
            Cost::from(terms::CostPart::exile_from_graveyard(8)).parts,
            vec![terms::CostPart::exile_from_graveyard(8)]
        );
        let tapped: Cost = tap(one(creature())).into();
        assert_eq!(
            tapped.parts,
            vec![terms::CostPart::tap_exactly(1, creature())]
        );
        let tapped_two: Cost = tap(2 * creature()).into();
        assert_eq!(
            tapped_two.parts,
            vec![terms::CostPart::tap_exactly(2, creature())]
        );
        let tapped_up_to: Cost = tap(up_to(1, creature())).into();
        assert_eq!(
            tapped_up_to.parts,
            vec![terms::CostPart::tap_up_to(1, creature())]
        );
        let discarded: Cost = discard(1).into();
        assert_eq!(discarded.parts, vec![terms::CostPart::discard_from_hand(1)]);
        let discarded_land: Cost = discard(one(card_type(LAND))).into();
        assert_eq!(
            discarded_land.parts,
            vec![terms::CostPart::discard_land_from_hand(1)]
        );
        let _ = GRAVEYARD;
        let alternative: terms::Modification =
            (pay(cost![5, U]) & sacrifice(one(creature()))).rather_than(MANA_COST).into();
        assert!(matches!(
            alternative,
            terms::Modification::Cost(ref casting)
                if matches!(&**casting, cost if cost.rather_than.is_some() && (cost.pay.mana == cost![5, U] && cost.pay.parts.len() == 1))
        ));
        let _ = logic::Mana::default();
        assert!(Cost::not_a_cost().has_unpayable_part());
        assert!(!mana_only.has_unpayable_part());
    }
}
