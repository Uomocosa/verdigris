use crate::LIBRARY;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// The player who controls the spell or ability being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct You;

#[rustfmt::skip]
impl You {
    /// 603.5. Some triggered abilities’ effects are optional (they contain “may,” as in “At the
    /// beginning of your upkeep, you may draw a card”). These abilities go on the stack when they
    /// trigger, regardless of whether their controller intends to exercise the ability’s option or
    /// not. The choice is made when the ability resolves. Likewise, triggered abilities that have
    /// an effect “unless” something is true or a player chooses to do something will go on the
    /// stack normally; the “unless” part of the ability is dealt with when the ability
    /// resolves.
    #[must_use]
    pub fn may<M: May>(self, effect: M) -> M::Output { effect.may_by(self) }
    #[must_use]
    pub fn draw(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::draw(count)) }
    #[must_use]
    pub fn discard(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::discard(terms::Discarded::Count(count.into())).into()) }
    #[must_use]
    pub fn gain_life(self, life: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::gain_life(life)) }
    #[must_use]
    pub fn lose_life(self, life: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::lose_life(life)) }
    #[must_use]
    pub fn increase_speed(self, amount: u32) -> logic::Effect { self.do_(card_text::increase_speed(amount)) }
    #[must_use]
    pub fn mill(self, count: impl Into<terms::Amount>) -> logic::Effect { self.do_(card_text::mill(count)) }
    #[must_use]
    pub fn pay(self, cost: impl Into<terms::ScaledCost>) -> logic::Effect { self.do_(card_text::pay(cost).into()) }
    #[must_use]
    pub fn sacrifice(self, what: impl Into<terms::Sacrificed>) -> logic::Effect { self.do_(card_text::sacrifice(what).into()) }
    #[must_use]
    pub fn exile(self, what: impl Into<terms::Exiled>) -> logic::Effect { self.do_(card_text::exile(what).into()) }
    #[must_use]
    pub fn search(self, zone: terms::Zone) -> card_text::effects::SearchZone { card_text::search(zone).by(self) }
    #[must_use]
    pub fn shuffle(self) -> logic::Effect { self.do_(card_text::shuffle(LIBRARY.of(self))) }
    /// "Whenever you [definition]": `YOU.provided(GAIN_LIFE)`.
    #[must_use]
    pub fn provided<E: logic::RoleSet>(
        self,
        definition: logic::Definition<E>,
    ) -> card_text::abilities::typed_trigger::TypedTrigger<E> { logic::Filter::from(self).provided(definition) }
    /// "Whenever you cast [a spell]": `(spell & controlled_by(YOU)).provided(CAST)` (601.2a, 601.2i).
    #[must_use]
    pub fn cast(self, spell: logic::Filter) -> card_text::abilities::typed_trigger::TypedTrigger<events::Cast> { logic::Players::from(self).cast(spell) }
    #[must_use]
    pub fn get<G: logic::Gets>(self, got: G) -> G::Output { G::build(self.do_(logic::Effect::from_kind(got.kind()))) }
    #[must_use]
    pub fn win_the_game(self) -> logic::Effect { card_text::win_the_game().affected_by(terms::arg_ref::YOU) }
    /// "you have the city's blessing" (702.131c): you hold this designation.
    #[must_use]
    pub fn is(self, designation: terms::Designation) -> logic::Condition {
        logic::Condition::HasDesignation(designation).of(self)
    }
    /// "you have speed" (702.179a): a rule or effect has set your speed (702.179b).
    /// This is not "your speed is 0": having no speed reads as speed 0 only for an
    /// effect that refers to speed (702.179f), so this asks for the speed itself.
    #[must_use]
    pub fn has_speed(self) -> logic::Condition {
        card_text::has::<terms::Speed>().of(self)
    }
    /// 702.82a: “you may sacrifice any number of …” as the choice of an entering object.
    #[must_use]
    pub const fn may_sacrifice(self, cards: terms::AnyNumberOf) -> terms::EnteringChoice {
        terms::EnteringChoice::Sacrifice(cards)
    }
    /// 702.155b: “its controller chooses a number from one to that Saga’s final chapter
    /// number” as the choice of an entering object.
    #[must_use]
    pub const fn choose_number(self) -> terms::EnteringChoice {
        terms::EnteringChoice::ChooseNumber
    }
    /// 702.104a: “choose an opponent. That player may put an additional N +1/+1 counters
    /// on it as it enters” as the choice of an entering object.
    #[must_use]
    pub const fn choose_opponent(self) -> terms::EnteringChoice {
        terms::EnteringChoice::ChooseOpponent
    }
}

/// What `YOU.may(..)` accepts.
///
/// A plain effect stays an effect, and an action that is also a cost
/// (`pay(..)`, `sacrifice(..)`, a joined cost) stays one, so
/// `(pay(..) & sacrifice(..)).rather_than(..)` keeps its cost side.
pub trait May {
    type Output;

    fn may_by(self, who: You) -> Self::Output;
}

#[atomic_delegates]
impl You {
    /// 614.12a If a replacement effect that modifies how a permanent enters the battlefield
    /// requires a choice, that choice is made before the permanent enters the battlefield.
    #[must_use]
    pub const fn may_have(self, replacement: terms::Replacement) -> terms::OptionalEntering {}
}

impl You {
    #[must_use]
    pub fn do_(self, effect: logic::Effect) -> logic::Effect {
        if effect.affected.is_some() {
            effect
        } else {
            logic::Effect {
                affected: Some(self.into()),
                ..effect
            }
        }
    }
}

impl You {
    /// 611.2a: a restriction on the player you control (`YOU.cant(cast_spells())`), applied to
    /// that player as a lasting effect.
    pub fn cant<E: logic::Event>(self, restriction: logic::CantRestriction<E>) -> logic::Lasting {
        let modification = terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Event(restriction.event),
            change: terms::Change::Restrict {
                holder: terms::ArgRef::Arg(restriction.subject),
                restriction: logic::RestrictionId {
                    card: logic::RestrictionId::UNSET,
                    kind: "cant",
                    event: restriction.event,
                }
                .restriction(!restriction.condition),
            },
        });
        logic::Lasting::from(self.do_(logic::Effect::from_kind(
            terms::EffectKind::ApplyModification(modification),
        )))
    }
}

#[cfg(test)]
mod tests {
    use crate::CAST;
    use crate::GAIN_LIFE;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::CITYS_BLESSING;
    use crate::CREATURE;
    use crate::POISON;
    use crate::YOU;

    use super::You;

    #[test]
    fn test_usage() {
        let effect = YOU.draw(2);
        assert_eq!(
            effect.kind,
            terms::EffectKind::Draw(terms::Amount::Fixed(2))
        );
        assert_eq!(
            effect.affected,
            Some(terms::Subject::One(terms::arg_ref::YOU))
        );
        assert_eq!(effect.target, None);
        assert_eq!(
            You.discard(2).kind,
            terms::EffectKind::Discard(terms::Amount::Fixed(2))
        );
        assert_eq!(
            You.gain_life(1).kind,
            terms::EffectKind::GainLife(terms::Amount::Fixed(1))
        );
        assert_eq!(
            You.lose_life(2).kind,
            terms::EffectKind::LoseLife(terms::Amount::Fixed(2))
        );
        assert_eq!(
            You.mill(5).kind,
            terms::EffectKind::Mill(terms::Amount::Fixed(5))
        );
        assert_eq!(
            You.increase_speed(1).kind,
            terms::EffectKind::IncreaseSpeed(terms::Amount::Fixed(1))
        );
        assert_eq!(
            YOU.has_speed(),
            card_text::has::<terms::Speed>().of(YOU),
            "702.179a/b: having speed is a speed having been set, not speed 0 (702.179f)"
        );
        assert_ne!(
            YOU.has_speed(),
            card_text::speed().of(YOU).is(card_text::exactly(0))
        );
        assert_eq!(
            You.cast(card_text::spell() & !card_text::card_type(CREATURE)),
            (card_text::spell()
                & !card_text::card_type(terms::CardType::Creature)
                & card_text::controlled_by(logic::Players::You))
            .provided(CAST)
        );
        assert_eq!(
            You.provided(GAIN_LIFE),
            logic::Filter::from(logic::Players::You).provided(GAIN_LIFE)
        );
        assert_eq!(
            You.win_the_game(),
            card_text::win_the_game().affected_by(terms::arg_ref::YOU)
        );
        let blessing = YOU.get(CITYS_BLESSING).for_the_rest_of_the_game();
        assert_eq!(
            blessing.kind,
            terms::EffectKind::BecomeDesignation(CITYS_BLESSING)
        );
        assert_eq!(blessing.object, Some(terms::arg_ref::YOU));
        assert_eq!(blessing.affected, None);
        assert_eq!(blessing.duration, terms::Duration::UntilEndOfGame);
        assert_eq!(
            card_text::put_counters(3 * POISON).on(terms::arg_ref::YOU).kind,
            terms::EffectKind::PutCounters {
                kind: POISON,
                amount: terms::Amount::Fixed(3),
            }
        );
        let chained = card_text::draw(1) & card_text::lose_life(1);
        let done = YOU.do_(chained);
        assert_eq!(
            done.affected,
            Some(terms::Subject::One(terms::arg_ref::YOU))
        );
        let kept = YOU.do_(YOU.draw(1));
        assert_eq!(
            kept.affected,
            Some(terms::Subject::One(terms::arg_ref::YOU))
        );
        let optional = YOU.may(YOU.draw(1));
        assert_eq!(optional.may, Some(terms::Subject::One(terms::arg_ref::YOU)));
        assert_eq!(optional.object, None);
        assert_eq!(YOU.choose_number(), terms::EnteringChoice::ChooseNumber);
        assert_eq!(YOU.choose_opponent(), terms::EnteringChoice::ChooseOpponent);
        let optional_entering = YOU.may_have(card_text::enters_with(1 * POISON));
        assert_eq!(optional_entering.otherwise, None);
        assert_eq!(
            optional_entering.replacement,
            card_text::enters_with(1 * POISON)
        );
    }
}
