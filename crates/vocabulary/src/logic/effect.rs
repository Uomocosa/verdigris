use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// One effect of an ability, with its target, subject and duration. `may` names who decides, as
/// the effect is applied, whether it happens (603.5, 608.2d). `object` is the "that object" slot.
///
/// `&` keeps the head effect's target, affected, duration, object and `then`; a later effect
/// contributes only its kind (and its may), so effects differing in those slots must be listed
/// as separate effects, not chained with `&`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Effect {
    pub kind: terms::EffectKind,
    pub follow_ups: [Option<terms::EffectKind>; 4],
    pub then: Option<Box<Self>>,
    pub target: Option<logic::Target>,
    pub affected: Option<terms::Subject>,
    pub duration: terms::Duration,
    pub may: Option<terms::Subject>,
    pub object: Option<terms::ArgRef>,
}

#[atomic_delegates]
impl Effect {
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}
}

/// “You may pay [cost] rather than pay this spell’s mana cost” (118.9).
///
/// An alternative casting cost, written as an ability of the spell (702.76a prowl). Built by
/// `YOU.may(pay(mana)).rather_than(MANA_COST)`; `.if_(condition)` adds the condition that
/// must hold for the cost to be offered (601.2b, 601.2f), and `.from(zone)` the zone the
/// spell is cast from for this cost (the caster’s hand unless stated). The enclosing
/// keyword stamps its id onto the cost (`Keyword::abilities`); the builder does not name it.
/// `.with(part)` adds a non-mana part of the cost (702.119a: “paying [cost] and sacrificing a
/// creature”), as `MayPay::with` does for a mana-symbol cost.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RatherThan {
    pub(crate) mana: logic::Cost,
    pub(crate) parts: Vec<terms::CastCostPart>,
    pub(crate) condition: Option<logic::Condition>,
    pub(crate) from: terms::ZoneName,
}

#[atomic_delegates]
impl RatherThan {
    pub(crate) fn build(self, condition: Option<logic::Condition>) -> terms::Modification {}
}

#[rustfmt::skip]
impl RatherThan {
    /// “if [condition]” (702.76a): the cost is offered only while the condition holds.
    #[must_use]
    pub fn if_(self, condition: logic::Condition) -> terms::Modification { self.build(Some(condition)) }

    /// The zone this cost casts the spell from (702.34a flashback: the graveyard).
    #[must_use]
    pub const fn from(mut self, zone: terms::ZoneName) -> Self { self.from = zone; self }

    /// A non-mana part of this cost, paid with it (702.119a: sacrificing a creature).
    #[must_use]
    pub fn with(mut self, part: terms::CastCostPart) -> Self { self.parts.push(part); self }
}

impl From<RatherThan> for terms::Modification {
    fn from(cost: RatherThan) -> Self {
        cost.build(None)
    }
}

impl Effect {
    /// Copies of a spell leave out the spell ability of the named keyword, as in 702.50a (“copy
    /// this spell except for its epic ability”).
    #[must_use]
    pub const fn except(mut self, keyword: &logic::Keyword) -> Self {
        if let terms::EffectKind::CopySpell { except, .. } = &mut self.kind {
            *except = Some(keyword.id);
        }
        self
    }
}

impl Effect {
    /// 113.3a: `last` runs after this effect and after every effect already chained after it
    /// (`then`); this effect keeps its own target, subject and duration.
    #[must_use]
    pub fn append_last(self, last: Self) -> Self {
        match self.then {
            None => Self {
                then: Some(Box::new(last)),
                ..self
            },
            Some(next) => Self {
                then: Some(Box::new((*next).append_last(last))),
                ..self
            },
        }
    }
}

impl std::ops::BitAnd for Effect {
    type Output = Self;

    fn bitand(self, next: Self) -> Self {
        let Self {
            kind,
            follow_ups,
            target,
            affected,
            duration,
            may,
            object,
            then,
        } = self;
        let may = next.may.or(may);
        match follow_ups {
            [None, second, third, fourth] => Self {
                kind,
                follow_ups: [Some(next.kind), second, third, fourth],
                target,
                affected,
                duration,
                may,
                object,
                then,
            },
            [first, None, third, fourth] => Self {
                kind,
                follow_ups: [first, Some(next.kind), third, fourth],
                target,
                affected,
                duration,
                may,
                object,
                then,
            },
            [first, second, None, fourth] => Self {
                kind,
                follow_ups: [first, second, Some(next.kind), fourth],
                target,
                affected,
                duration,
                may,
                object,
                then,
            },
            [first, second, third, None] => Self {
                kind,
                follow_ups: [first, second, third, Some(next.kind)],
                target,
                affected,
                duration,
                may,
                object,
                then,
            },
            _ => {
                Self::assert_chain_has_room(&follow_ups);
                Self {
                    kind,
                    follow_ups,
                    then,
                    target,
                    affected,
                    duration,
                    may,
                    object,
                }
            }
        }
    }
}

#[atomic_delegates]
impl Effect {
    #[must_use]
    pub fn to(self, target: impl Into<logic::Target>) -> Self {}

    /// 118.9: “You may pay [cost] rather than pay this spell’s mana cost” — the paid effect
    /// becomes an alternative casting cost (`logic::RatherThan`), finished by `.if_(..)`.
    #[must_use]
    pub fn rather_than(self, instead_of: terms::ManaCost) -> logic::RatherThan {}

    #[must_use]
    pub fn affected_by(self, affected: impl Into<terms::Subject>) -> Self {}

    #[must_use]
    pub fn object_from(self, object: impl Into<terms::ArgRef>) -> Self {}

    /// The effect's object is the target, and the object it moves is linked to that target
    /// under the designation (the 702.55a “exile it haunting target creature” shape).
    #[must_use]
    pub fn linked_to(
        self,
        target: impl Into<logic::Target>,
        designation: terms::Designation,
    ) -> Self {
    }

    /// 406.3: the exiled object is exiled face down, marked by [`crate::FACE_DOWN`] on the new
    /// object.
    #[must_use]
    pub fn face_down(self) -> Self {}

    /// 702.75a: the put goes in a random order (701.24a, through the seeded `GameRng`).
    #[must_use]
    pub const fn in_random_order(self) -> Self {}

    #[must_use]
    pub fn then(self, follow_up: impl FnOnce(logic::Created) -> Self) -> Self {}

    /// 608.2c: the instructions before a trailing may-or-else resolve first, then the choice.
    ///
    /// Returns `(before, may)`: `before` is the chain without its last may-or-else, `may` is that
    /// instruction as an effect of its own carrying the chain's `may` subject. `None` when the
    /// chain has no trailing may-or-else, or has a `then` that would run after it (a bare
    /// may-or-else whose yes branch pays is the exception: it splits so the payment can be held).
    #[must_use]
    pub fn split_at_may(&self) -> Option<(Self, Self)> {}

    /// 608.2c: the instructions before an untargeted choice resolve first, then the choice is
    /// announced while applying the effect (608.2d); the instructions after it wait for the
    /// answer. Returns `(before, rest)`: `before` is the chain up to and including the first
    /// `Choose`, `rest` is what follows it. `None` when the chain has no `Choose` with an
    /// instruction after it.
    #[must_use]
    pub fn split_at_choose(&self) -> Option<(Self, Self)> {}
}

impl Effect {
    #[must_use]
    pub const fn modes(&self) -> Option<&terms::Modes> {
        match &self.kind {
            terms::EffectKind::Modes(modes) => Some(modes),
            _ => None,
        }
    }

    /// 603.5, 608.2d: the "If you don't, ..." half of a "you may ...". The yes branch is this
    /// effect as written; the no branch is `otherwise`. The result keeps `may`, so the engine
    /// still asks, then takes one branch from the answer.
    ///
    /// # Notes
    ///
    /// It must follow a `may`: with no `may` no choice is asked and the performer never
    /// unwraps it (it logs and does nothing). The yes branch's own follow-ups stay in the
    /// branch; the may-or-else itself carries none, so `split_at_may` can hold it.
    #[must_use]
    pub fn otherwise(self, otherwise: impl Into<Self>) -> Self {
        let then = Self {
            may: None,
            ..self.clone()
        };
        Self {
            kind: terms::EffectKind::MayOrElse {
                then: Box::new(then),
                otherwise: Box::new(otherwise.into()),
            },
            follow_ups: [None, None, None, None],
            ..self
        }
    }

    /// 118.12a Some spells, activated abilities, and triggered abilities read, “[Do something]
    /// unless [a player does something else].” This means the same thing as “[A player may do
    /// something else]. If [that player doesn’t], [do something].”
    ///
    /// The chooser is the player `instead` affects.
    #[must_use]
    pub fn unless(self, instead: impl Into<Self>) -> Self {
        let instead = instead.into();
        Self {
            may: instead.affected,
            ..instead
        }
        .otherwise(self)
    }
}

impl Effect {
    pub(crate) const fn from_kind(kind: terms::EffectKind) -> Self {
        Self {
            kind,
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        }
    }

    /// 122.6a If an object enters the battlefield with counters on it, the effect causing the
    /// object to be given counters may specify which player puts those counters on it. If the
    /// effect doesn’t specify a player, the object’s controller puts those counters on it.
    #[must_use]
    pub fn with(mut self, amount: impl Into<terms::CounterAmount>) -> Self {
        if let terms::EffectKind::PutIntoZone { counters, .. } = &mut self.kind {
            counters.push(amount.into());
        }
        self
    }

    pub(crate) fn for_subject(kind: terms::EffectKind, subject: logic::EffectSubject) -> Self {
        let mut effect = Self::from_kind(kind);
        match subject {
            logic::EffectSubject::Target(target) => effect.target = Some(target),
            logic::EffectSubject::Object(reference) => effect.object = Some(reference),
        }
        effect
    }
}

impl Effect {
    pub(crate) fn assert_chain_has_room(follow_ups: &[Option<terms::EffectKind>; 4]) {
        let is_full = matches!(follow_ups, [Some(_), Some(_), Some(_), Some(_)]);
        assert!(
            !is_full,
            "an Effect chain holds at most 4 follow-up effects"
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::card_text::power;
    use crate::cost;
    use crate::logic;

    use crate::terms;

    use crate::BATTLEFIELD;
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::POISON;
    use crate::THIS;
    use crate::YOU;
    use crate::any_target;
    use crate::terms::arg_ref::OWNER;

    #[test]
    fn test_usage() {
        let effect = THIS.deal(card_text::damage(3)).to(card_text::target(1, any_target()));
        assert_eq!(
            effect.kind,
            terms::EffectKind::Damage(terms::Amount::Fixed(3))
        );
        assert_eq!(effect.target, Some(card_text::target(1, any_target())));
        let from_power =
            THIS.deal(card_text::damage(power().of(THIS))).to(card_text::target(1, any_target()));
        assert_eq!(
            from_power.kind,
            terms::EffectKind::Damage(terms::Amount::Characteristic(power().of(THIS)))
        );
        let sequence = card_text::draw(2) & card_text::lose_life(2);
        assert_eq!(
            sequence.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(2))
        );
        assert_eq!(
            sequence.follow_ups[0],
            Some(terms::EffectKind::LoseLife(terms::Amount::Fixed(2)))
        );
        let longer = sequence & card_text::get(3 * POISON);
        assert_eq!(
            longer.follow_ups[1],
            Some(terms::EffectKind::PutCounters {
                kind: POISON,
                amount: terms::Amount::Fixed(3),
            })
        );
        let entered = card_text::put(card_text::target(1, card_text::any_target()))
            .into(BATTLEFIELD.under(OWNER))
            .with(1 * MINUS_ONE_MINUS_ONE);
        assert_eq!(
            entered.kind,
            terms::EffectKind::PutIntoZone {
                zone: BATTLEFIELD.under(OWNER),
                counters: vec![1 * MINUS_ONE_MINUS_ONE],
                from: None,
                tapped: false,
                enters_face: None,
            }
        );
        let full = longer & card_text::gain_life(1) & card_text::discard(1);
        assert_eq!(
            full.follow_ups[2],
            Some(terms::EffectKind::GainLife(terms::Amount::Fixed(1)))
        );
        assert_eq!(
            full.follow_ups[3],
            Some(terms::EffectKind::Discard(terms::Amount::Fixed(1)))
        );
    }

    #[test]
    #[should_panic(expected = "an Effect chain holds at most 4 follow-up effects")]
    fn a_fifth_follow_up_overflows_the_chain() {
        let _ = card_text::draw(1)
            & card_text::lose_life(1)
            & card_text::gain_life(1)
            & card_text::mill(1)
            & card_text::discard(1)
            & card_text::get(1 * POISON);
    }

    #[test]
    fn remove_from_builds_a_counter_removal_effect() {
        let effect: logic::Effect =
            card_text::remove(1 * terms::CounterId("122.1/time")).from(THIS).into();
        assert_eq!(
            effect.kind,
            terms::EffectKind::RemoveCounters {
                kind: terms::CounterId("122.1/time"),
                amount: terms::Amount::Fixed(1),
            }
        );
        assert!(effect.object.is_some());
    }

    #[test]
    fn if_you_cant_branches_on_the_removed_counters() {
        let effect = card_text::remove(1 * terms::CounterId("122.1/time"))
            .from(THIS)
            .if_you_cant(card_text::sacrifice(THIS));
        let terms::EffectKind::Conditional {
            when,
            then,
            otherwise,
        } = &effect.kind
        else {
            panic!("if_you_cant must build a conditional effect");
        };
        assert_eq!(
            *when,
            card_text::counters(terms::CounterId("122.1/time")).of(THIS).is(card_text::at_least(1))
        );
        assert_eq!(
            **then,
            terms::EffectKind::RemoveCounters {
                kind: terms::CounterId("122.1/time"),
                amount: terms::Amount::Fixed(1),
            }
        );
        assert_eq!(**otherwise, terms::EffectKind::SacrificeObject);
        assert!(effect.object.is_some());
    }

    #[test]
    fn otherwise_keeps_the_may_and_offers_two_branches() {
        let effect = YOU.may(card_text::draw(1)).otherwise(card_text::gain_life(1));
        assert_eq!(effect.may, Some(terms::Subject::One(terms::arg_ref::YOU)));
        let terms::EffectKind::MayOrElse { then, otherwise } = &effect.kind else {
            panic!("otherwise must build a may-or-else effect");
        };
        assert_eq!(then.kind, terms::EffectKind::Draw(terms::Amount::Fixed(1)));
        assert_eq!(
            otherwise.kind,
            terms::EffectKind::GainLife(terms::Amount::Fixed(1))
        );
        let chained = YOU
            .may(card_text::draw(1) & card_text::gain_life(1))
            .otherwise(card_text::lose_life(1));
        assert_eq!(
            chained.follow_ups,
            [None, None, None, None],
            "the follow-ups are the yes branch's, not the may-or-else's own"
        );
        let terms::EffectKind::MayOrElse { then, .. } = &chained.kind else {
            panic!("otherwise must build a may-or-else effect");
        };
        assert_eq!(
            then.follow_ups[0],
            Some(terms::EffectKind::GainLife(terms::Amount::Fixed(1)))
        );
    }

    #[test]
    fn pay_builds_a_scaled_cost_effect() {
        let effect = card_text::pay(cost![1] * terms::Amount::Fixed(3));
        assert_eq!(
            effect.kind,
            terms::EffectKind::Pay(terms::ScaledCost {
                cost: cost![1],
                times: terms::Amount::Fixed(3),
            })
        );
    }

    #[test]
    fn a_chained_may_belongs_to_the_chain() {
        let chained = card_text::draw(1) & YOU.may(card_text::gain_life(1));
        assert_eq!(chained.may, Some(terms::Subject::One(terms::arg_ref::YOU)));
    }
}
