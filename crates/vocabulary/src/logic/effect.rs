use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// One effect of an ability, with its target, subject and duration. `may` names who decides, as
/// the effect is applied, whether it happens (603.5, 608.2d). `object` is the "that object" slot.
///
/// `&` joins a later effect into this one's follow-ups only while this effect has no `then`
/// yet and it shares this effect's target, affected player, object and duration (or leaves a
/// slot unstated); otherwise the later effect is chained whole after every instruction
/// already here, so nothing of it is dropped and it runs in the order written (608.2c).
/// When the follow-ups are full the later effect is chained whole too.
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
    pub fn from(mut self, zone: impl Into<terms::ZoneName>) -> Self { self.from = zone.into(); self }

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

    fn shares_slots_with(&self, head: &Self) -> bool {
        let bare = self.then.is_none() && self.follow_ups.iter().all(Option::is_none);
        bare && (self.target.is_none() || self.target == head.target)
            && (self.affected.is_none() || self.affected == head.affected)
            && (self.object.is_none() || self.object == head.object)
            && (self.duration == terms::Duration::Instant
                || head.duration == terms::Duration::Instant
                || self.duration == head.duration)
    }

    fn join_follow_up(mut self, mut next: Self) -> Self {
        self.may = next.may.take().or_else(|| self.may.take());
        if self.duration == terms::Duration::Instant {
            self.duration = next.duration;
        }
        match self.follow_ups.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(next.kind);
                self
            }
            None => self.append_last(next),
        }
    }
}

/// An effect may also be written bare after “instead” (`Would::instead`): it ignores the
/// replaced event’s roles and is itself. The closure form reads the same roles instead.
#[rustfmt::skip]
impl<H> FnOnce<(H,)> for Effect {
    type Output = Self;

    extern "rust-call" fn call_once(self, _roles: (H,)) -> Self {
        self
    }
}

impl std::ops::BitAnd for Effect {
    type Output = Self;

    fn bitand(self, next: Self) -> Self {
        if self.then.is_none() && next.shares_slots_with(&self) {
            self.join_follow_up(next)
        } else {
            self.append_last(next)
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

    /// 702.35a: “If that player doesn’t [cast it], they put this card into their
    /// graveyard” — on a cast-for-cost effect, the card goes to its owner's graveyard
    /// when the cast does not happen.
    #[must_use]
    pub fn to_graveyard_if_not_cast(self) -> Self {}

    pub(crate) fn fill_cast_zone(&mut self, zone: terms::ZoneName) {}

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
    /// A bare may that pays (118.12) splits the same way, held as a may-or-else whose no branch
    /// does nothing.
    #[must_use]
    pub fn split_at_may(&self) -> Option<(Self, Self)> {}

    /// The branch after this effect. After a `may` it is the "If you don't, ..." half
    /// (603.5, 608.2d): the yes branch is this effect as written, the result keeps `may`, so
    /// the engine still asks, then takes one branch from the answer. After an `if_` it is the
    /// conditional's other branch, taken while the effect is applied. The may form must
    /// follow a `may`: with no `may` no choice is asked and the performer never unwraps it
    /// (it logs and does nothing). The yes branch's own follow-ups stay in the branch; the
    /// may-or-else itself carries none, so `split_at_may` can hold it.
    #[must_use]
    pub fn otherwise(self, otherwise: impl Into<Self>) -> Self {}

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
    fn a_fifth_follow_up_is_chained_after_the_chain() {
        let full = card_text::draw(1)
            & card_text::lose_life(1)
            & card_text::gain_life(1)
            & card_text::mill(1)
            & card_text::discard(1)
            & card_text::get(1 * POISON);
        assert_eq!(
            full.then.as_deref().map(|effect| &effect.kind),
            Some(&terms::EffectKind::PutCounters {
                kind: POISON,
                amount: terms::Amount::Fixed(1),
            }),
            "nothing is dropped when the four follow-ups are full"
        );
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
    fn bitand_keeps_the_second_effects_own_slots() {
        let creature = card_text::target(1, card_text::any_target());
        let land = card_text::target(1, card_text::player());
        let both = card_text::destroy(creature.clone()) & card_text::destroy(land.clone());
        assert_eq!(both.target, Some(creature.clone()));
        let shared = creature.clone().tap() & creature.clone().untap();
        assert_eq!(shared.follow_ups[0], Some(terms::EffectKind::Untap));
        assert!(
            shared.then.is_none(),
            "a shared target stays joined on purpose"
        );
        let then = both.then.as_deref().expect("the second target survives as a follow-up");
        assert_eq!(then.target, Some(land));
        let drawn = creature.clone().tap() & YOU.draw(1);
        assert_eq!(drawn.target, Some(creature));
        assert_eq!(
            drawn.then.as_deref().map(|effect| effect.affected),
            Some(Some(terms::Subject::One(terms::arg_ref::YOU))),
            "the second effect's affected player survives"
        );
        let sequenced = card_text::draw(1).then(|_| card_text::lose_life(1));
        let chained = card_text::gain_life(1) & sequenced;
        let follow_up =
            chained.then.as_deref().expect("a second effect with its own `then` is kept whole");
        assert_eq!(
            follow_up.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(1))
        );
        assert_eq!(
            follow_up.then.as_deref().map(|effect| &effect.kind),
            Some(&terms::EffectKind::LoseLife(terms::Amount::Fixed(1)))
        );
    }

    #[test]
    fn a_bare_effect_after_a_targeted_one_runs_after_it() {
        let first = card_text::target(1, card_text::any_target());
        let second = card_text::target(2, card_text::any_target());
        let sequence = card_text::destroy(first) & card_text::exile(second) & card_text::draw(1);
        assert_eq!(
            sequence.follow_ups,
            [None, None, None, None],
            "the draw must not jump into the first effect's follow-ups, ahead of the exile"
        );
        let exile = sequence.then.as_deref().expect("the exile is chained second");
        assert_eq!(exile.kind, terms::EffectKind::Exile);
        assert_eq!(
            exile.then.as_deref().map(|effect| &effect.kind),
            Some(&terms::EffectKind::Draw(terms::Amount::Fixed(1))),
            "the draw runs after the exile, in the order written"
        );
        let chained =
            card_text::draw(1).then(|_| card_text::lose_life(1)) & card_text::gain_life(1);
        assert_eq!(chained.follow_ups, [None, None, None, None]);
        assert_eq!(
            chained
                .then
                .as_deref()
                .and_then(|effect| effect.then.as_deref())
                .map(|effect| &effect.kind),
            Some(&terms::EffectKind::GainLife(terms::Amount::Fixed(1)))
        );
    }

    #[test]
    fn if_makes_every_joined_instruction_conditional() {
        fn assert_conditional(kind: &terms::EffectKind, chosen: &terms::EffectKind) {
            let terms::EffectKind::Conditional {
                when: gate,
                then: branch,
                otherwise: other,
            } = kind
            else {
                panic!("every instruction of an if_ effect is conditional");
            };
            assert_eq!(*gate, logic::Condition::True);
            assert_eq!(&**branch, chosen);
            assert_eq!(**other, terms::EffectKind::Nothing);
        }
        let joined = (card_text::draw(1) & card_text::lose_life(1)).if_(logic::Condition::True);
        assert_conditional(
            &joined.kind,
            &terms::EffectKind::Draw(terms::Amount::Fixed(1)),
        );
        assert_conditional(
            &joined.follow_ups[0].clone().expect("the joined follow-up survives"),
            &terms::EffectKind::LoseLife(terms::Amount::Fixed(1)),
        );
        assert!(
            joined.then.is_none(),
            "a joined follow-up is checked in the same pass as the first instruction"
        );
        let chained = (card_text::draw(1) & card_text::lose_life(1))
            .then(|_| card_text::gain_life(1))
            .if_(logic::Condition::True);
        let after = chained.then.as_deref().expect("the chained effect survives");
        assert!(
            chained.then.is_some(),
            "a chained then is wrapped too, but checked again later, after the earlier instructions happened (no card reaches a case where that differs)"
        );
        assert_conditional(
            &after.kind,
            &terms::EffectKind::GainLife(terms::Amount::Fixed(1)),
        );
    }

    #[test]
    fn an_instant_first_effect_takes_the_next_effects_duration() {
        let creature = card_text::target(1, card_text::any_target());
        let lasts = logic::Lasting::from(creature.clone().tap()).until_end_of_turn();
        let joined = card_text::put_counters(1 * POISON).to(creature.clone()) & lasts;
        assert_eq!(
            joined.kind,
            terms::EffectKind::PutCounters {
                kind: POISON,
                amount: terms::Amount::Fixed(1),
            }
        );
        assert_eq!(
            joined.duration,
            terms::Duration::UntilEndOfTurn,
            "an instant head joined with a lasting follow-up takes its duration"
        );
        assert_eq!(
            joined.follow_ups[0],
            Some(terms::EffectKind::Tap),
            "the lasting effect is the head's follow-up"
        );
        assert!(
            joined.then.is_none(),
            "a shared target stays joined on purpose"
        );
        let other = card_text::target(1, card_text::player());
        let unjoined = card_text::put_counters(1 * POISON).to(other)
            & logic::Lasting::from(creature.tap()).until_end_of_turn();
        assert_eq!(
            unjoined.duration,
            terms::Duration::Instant,
            "a head that does not share its slots keeps its own duration"
        );
        assert!(
            unjoined.then.is_some(),
            "a different target is chained whole, not joined"
        );
    }

    #[test]
    fn a_chained_may_belongs_to_the_chain() {
        let chained = card_text::draw(1) & YOU.may(card_text::gain_life(1));
        assert_eq!(chained.may, Some(terms::Subject::One(terms::arg_ref::YOU)));
    }
}
