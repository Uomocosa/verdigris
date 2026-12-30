use atomic_delegate_macros::atomic_delegates;

use crate::card_text;
use crate::events;
use crate::logic;
use crate::logic::dealt::Dealt;
use crate::terms;

/// The spell or ability whose text is being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct This;

/// What `THIS.is(..)` asks: a designation the object carries, or a condition already written
/// about THIS (a composed condition such as `suspended()`).
pub trait IsOfThis {
    fn of_this(self, this: This) -> logic::Condition;
}

impl IsOfThis for terms::Designation {
    fn of_this(self, this: This) -> logic::Condition {
        logic::Condition::HasDesignation(self).of(this)
    }
}

impl IsOfThis for logic::Condition {
    fn of_this(self, _this: This) -> logic::Condition {
        self
    }
}

impl IsOfThis for logic::Filter {
    fn of_this(self, this: This) -> logic::Condition {
        self.of(this)
    }
}

/// `THIS | filter`: the source, or any object the filter names, as one filter.
#[rustfmt::skip]
impl std::ops::BitOr<logic::Filter> for This {
    type Output = logic::Filter;
    fn bitor(self, rhs: logic::Filter) -> logic::Filter { logic::Filter::source() | rhs }
}

#[rustfmt::skip]
impl This {
    /// "THIS may pay ...": names the mana a payment option stands in for (702.51a, 702.66a, 702.126a).
    #[must_use]
    pub const fn may_pay(self, symbol: terms::PaidSymbol) -> terms::MayPay { terms::MayPay { symbol } }
    /// "You may turn this permanent face up" (702.37e, 702.168d): a special action (116.2b),
    /// paid with `.by(pay(cost))`.
    #[must_use]
    pub const fn may_be_turned_face_up(self) -> logic::MayBeTurnedFaceUp { logic::MayBeTurnedFaceUp {} }
    #[must_use]
    pub fn as_<E: logic::event::Event>(self, holder: terms::ArgId) -> logic::event_rule::EventRule {
        logic::event_rule::EventRule::new::<E>(holder)
    }
    /// "Whenever this ..." with a definition: `THIS.provided(ATTACK_ALONE)`.
    #[must_use]
    pub fn provided<E: logic::RoleSet>(
        self,
        definition: logic::Definition<E>,
    ) -> terms::ThisProvided<E> {
        terms::ThisProvided(logic::Filter::source().provided(definition))
    }
    /// The owner of this spell or ability: the owner of the card it came from (110.2, 108.3).
    #[must_use]
    pub const fn owner(self) -> terms::ArgRef { events::AbilityContext::SPELL_OR_ABILITY.owner() }
    #[must_use]
    pub fn deal<D: Dealt>(self, dealt: D) -> D::Builder { dealt.build() }
    /// This permanent gets the change until a duration is stated (611.2a).
    pub fn apply(self, modification: terms::Modification) -> logic::Lasting { terms::ArgRef::from(self).apply(modification) }
    #[must_use]
    pub fn is(self, what: impl IsOfThis) -> logic::Condition {
        what.of_this(self)
    }
    /// "This permanent has a <kind> counter on it" (702.63a): at least one counter of the kind.
    #[must_use]
    pub fn has_counter(self, kind: terms::CounterId) -> logic::Condition {
        card_text::counters(kind).of(self).is(card_text::at_least(1))
    }
    /// "This permanent is attached to a <filter>" (702.151a): the equipped creature THIS is
    /// attached to matches the filter. `Condition::Enchanted` reads the ability source's
    /// `Enchanting`, and THIS is the source of the ability that asks.
    #[must_use]
    pub fn is_attached_to(self, filter: logic::Filter) -> logic::Condition {
        card_text::count(filter & logic::Condition::Enchanted).is(card_text::at_least(1))
    }
    /// "This targets [quality]" (702.5a: enchant restricts what an Aura spell can target):
    /// this spell or permanent's target is one matching `quality`, read back by
    /// `CardDefinition::enchant` to ask for that target as the spell is cast.
    #[must_use]
    pub const fn targets(self, quality: logic::Filter) -> terms::Modification { terms::Modification::Targets(quality) }
    /// "This permanent becomes ...": a designation marks it (`becomes(SOLVED)`), a type
    /// line changes its types until a duration is stated (205.1b).
    #[must_use]
    pub fn becomes<B: logic::Becomes<Self>>(self, what: B) -> B::Output {
        what.becomes(self)
    }
    #[must_use]
    pub fn get<G: logic::Gets>(self, got: G) -> G::Output { G::build(logic::Effect::from_kind(got.kind()).to(self)) }
    pub fn gain(self, ability: impl Into<logic::Ability>) -> logic::Lasting { logic::Lasting::from(logic::Effect::from_kind(ability.into().gain_kind()).to(self)) }
    /// "This permanent is a [type line] in addition to its other types" (702.161a,
    /// 205.1b): a continuous type change on THIS, creature or not.
    #[must_use]
    pub fn is_also(self, line: impl Into<logic::TypeLine>) -> terms::Continuous { card_text::all(logic::Filter::source()).becomes(line) }
    #[must_use]
    pub const fn is_every(self, _: terms::CreatureType) -> terms::Modification { terms::Modification::Characteristic(terms::Layered::BecomeEveryCreatureType) }
    #[must_use]
    pub const fn cant_be<E: logic::Event>(self, restriction: logic::CantRestriction<E>) -> logic::CantRestriction<E> { self.cant(restriction) }
    #[must_use]
    pub const fn ignores(self, restriction: logic::RestrictionId) -> logic::IgnoresRestriction { logic::IgnoresRestriction { restriction } }
    #[must_use]
    pub fn join(self, definition: impl Into<logic::Definition>) -> terms::Modification { definition.into().widened(logic::Condition::True) }
    #[must_use]
    pub const fn instead_of(self, result: terms::ResultId) -> logic::InsteadOf { logic::InsteadOf { result } }
    #[must_use]
    pub fn doesnt(self, verb: impl Into<logic::EventVerb>) -> logic::SkipEvent { logic::SkipEvent::of(verb.into()) }
}

impl This {
    #[must_use]
    pub const fn cant<E: logic::Event>(
        self,
        restriction: logic::CantRestriction<E>,
    ) -> logic::CantRestriction<E> {
        let _ = self;
        restriction
    }
}

#[rustfmt::skip]
impl This {
    /// 608.2g/118.9: cast this card during resolution paying `cost` rather than its mana
    /// cost. The enclosing keyword stamps its id and the zone the ability functions in,
    /// so neither is named here.
    #[must_use]
    pub fn cast_for(self, cost: logic::Mana) -> logic::Effect { terms::ArgRef::from(self).cast_for(cost) }
}

#[atomic_delegates]
impl This {
    /// "... becomes a 0/0 ...": set this permanent's base power and toughness (613.4b).
    pub fn base_pt(self, pt: terms::PowerToughness) -> logic::Lasting {}
    /// "You may cast this card from [zone]" (601.3, 702.34a): a waiver on `NOT_IN_HAND` while the
    /// spell is in its caster's `zone`. Ends in `.if_(...)` for a condition, `.with(..)` to also
    /// grant an additional cost tied to the zone (702.81a), or is used as is.
    #[must_use]
    pub fn may_be_cast_from(self, zone: impl Into<terms::ZoneName>) -> logic::MayCastFrom {}
    /// "You may cast this card" (702.162a: "any zone from which the spell may be cast"):
    /// no zone permission — only the zones the card may ordinarily be cast from, as the
    /// cost `.by(..)` names. Ends in `.transformed()` / `.converted()` and `.by(..)`.
    #[must_use]
    pub fn may_be_cast(self) -> logic::MayCastFrom {}
    /// "You may cast this card as [listed]" (702.37a, 702.168a): cast face down with the
    /// listed characteristics (708.2). No zone permission — only "any zone from which you
    /// could play the card" (702.37c); ends in `.by(..)`.
    #[must_use]
    pub fn may_be_cast_as(self, listed: terms::FaceDownCharacteristics) -> logic::MayCastFrom {}
    /// "This can't be cast from [condition]" (702.127a: "This half of this split card
    /// can't be cast from any zone other than a graveyard"): a `Restrict` on the cast
    /// while the condition holds. The restriction id is empty here; the enclosing
    /// keyword stamps its own onto it (`Modification::stamp_instance`), since the
    /// builder that writes the restriction does not name it.
    #[must_use]
    pub fn cant_be_cast_from(self, condition: &logic::Condition) -> terms::Modification {}
    #[must_use]
    pub fn counts_as(self, definition: impl Into<logic::Condition>) -> logic::CountsAsDefinition {}
    /// "This spell costs {N} less to cast": a cost reduction on the cast of this object (601.2f).
    #[must_use]
    pub fn costs_less(self, amount: impl Into<terms::CostAmount>) -> terms::Modification {}
    #[must_use]
    pub fn has_colors(self, colors: impl IntoIterator<Item = terms::Color>) -> terms::Modification {
    }

    /// "This object has '[ability]'" (702.178a, 702.186b): a continuous ability giving
    /// THIS the ability, creature or not. Unlike [`This::gain`], which is a one-shot
    /// lasting effect, this holds as long as its `as_long_as` condition holds.
    #[must_use]
    pub fn has(self, ability: impl Into<logic::Ability>) -> terms::Continuous {}

    /// "It's not a [card type]" (702.176a, 613.1d): THIS loses the card type, as a
    /// continuous ability, creature or not.
    #[must_use]
    pub fn is_not_a(self, card_type: terms::CardType) -> terms::Continuous {}

    #[must_use]
    pub const fn may<E: logic::Event>(
        self,
        verb: &logic::CantRestriction<E>,
    ) -> logic::MayPermission {
    }
    /// “This may be designated a commander with [quality]” (702.124h–m): the other
    /// commander must match `quality` (702.124a: partner abilities “function before
    /// the game begins”), read back by `CardDefinition::may_be_commander_with`.
    /// Ends in `.the_other_commander_must_match_too()` where the ability asks it
    /// of both cards (702.124h/i/j: “if each of them …”).
    #[must_use]
    pub fn may_be_commander_with(self, quality: logic::Filter) -> logic::MayBeCommanderWith {}
    /// "Splice onto [quality] [cost]" (702.47a): this card may be revealed from
    /// your hand as you cast a [quality] spell, that spell gains this card's
    /// rules text, and [cost] is paid as an additional cost to cast that spell.
    /// Ends in `.functions_in(HAND)` (702.47a: it functions while a card is in
    /// your hand), under `YOU.may(..)`.
    #[must_use]
    pub fn splice_onto(self, quality: logic::Filter, cost: logic::Mana) -> logic::Splice {}
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::TIME;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(
            THIS.has_counter(TIME),
            card_text::counters(TIME).of(THIS).is(card_text::at_least(1))
        );
        assert_eq!(
            THIS.is_also(crate::ARTIFACT & crate::CREATURE),
            card_text::all(logic::Filter::source()).becomes(crate::ARTIFACT & crate::CREATURE),
            "702.161a: an artifact creature in addition to its other types"
        );
        assert_eq!(
            THIS.targets(card_text::creature()),
            terms::Modification::Targets(card_text::creature()),
            "702.5a: this targets a creature"
        );
        assert_eq!(
            THIS.may_be_commander_with(card_text::creature()),
            logic::MayBeCommanderWith {
                quality: card_text::creature(),
                the_other_commander_must_match_too: false,
            },
            "702.124k/m: one of them is this card, the other answers the quality"
        );
        assert_eq!(
            THIS.may_be_commander_with(card_text::creature()).the_other_commander_must_match_too(),
            logic::MayBeCommanderWith {
                quality: card_text::creature(),
                the_other_commander_must_match_too: true,
            },
            "702.124h: each of them has partner, so the other must match back"
        );
        assert_eq!(
            terms::Modification::from(THIS.may_be_commander_with(card_text::creature())),
            terms::Modification::MayBeCommanderWith(Box::new(logic::MayBeCommanderWith {
                quality: card_text::creature(),
                the_other_commander_must_match_too: false,
            })),
            "702.124h–m: this may be designated a commander with a creature"
        );
        assert_eq!(
            THIS.is_attached_to(card_text::creature()),
            card_text::count(card_text::creature() & logic::Condition::Enchanted)
                .is(card_text::at_least(1))
        );
        assert_eq!(
            THIS.may_be_turned_face_up(),
            logic::MayBeTurnedFaceUp {},
            "702.37e"
        );
        assert_eq!(
            THIS.is(crate::card_text::permanent()),
            crate::card_text::permanent().of(THIS),
            "702.24a: this permanent is on the battlefield"
        );
    }
}
