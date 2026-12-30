use crate::logic;
use crate::terms;

use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::traits::to_datalog::ToDatalog;

/// A question asked of game state by an ability or a restriction.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Condition {
    Has(logic::ComponentRef),
    HasKeyword(terms::KeywordId),
    /// 702.112b
    ///
    /// Renowned is a designation that has no rules meaning other than to act as a marker that the
    /// renown ability and other spells and abilities can identify. Only permanents can be or become
    /// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the
    /// battlefield. Renowned is neither an ability nor part of the permanent’s copiable values.
    HasDesignation(terms::Designation),
    PointsTo(logic::ComponentRef, terms::ArgRef),
    /// 607.1: the subject is linked under this designation to the referenced object, as a card
    /// in exile haunts the creature it is linked to (702.55b).
    LinkedTo(terms::Designation, terms::ArgRef),
    Is(terms::ArgRef),
    CardType(terms::CardType),
    Color(terms::Color),
    Subtype(terms::SubtypeId),
    Supertype(terms::Supertype),
    Spell,
    /// 108.2: when a rule or text refers to a "card", it means only a Magic card or an object
    /// represented by a Magic card. 702.99a: "If this spell is represented by a card". A copy of
    /// a spell (707.10) and a copy of a card cast as a spell (707.12) are not represented by a
    /// card, so this is false for them.
    RepresentedByCard,
    /// 102.2: “In a two-player game, a player’s opponent is the other player.” 102.3: “In a
    /// multiplayer game between teams, a player’s teammates are the other players on their
    /// team, and the player’s opponents are all players not on their team.” 109.4: “Only
    /// objects on the stack or on the battlefield have a controller.” The subject is a
    /// player, and it is one of these players — not an object controlled by one.
    IsOneOfThesePlayers(logic::Players),
    ControlledBy(logic::Players),
    /// 115.1: the subject is controlled by the player chosen for this target
    /// (“lands target player controls”); the builder that turns the filter into
    /// an effect hoists the target onto the effect and rewrites this to the
    /// chosen target at its index, so the engine only sees that rewritten form.
    ///
    /// # Notes
    ///
    /// Outside `each(..)` — and for a second, different target inside one `each(..)` —
    /// the target is never hoisted, so `ControlledByTarget` reaches the engine
    /// unrewritten and evaluates silently false
    /// (`crates/rule-engine/mtds/rules/eval_with_proposal.rs:51`). No card in the pool
    /// uses either shape.
    ControlledByTarget(Box<logic::Target>),
    OwnedBy(logic::Players),
    Enchanted,
    Characteristic(terms::Characteristic, logic::Comparison),
    PlayerValue(terms::PlayerQuantity, logic::Comparison),
    Of(terms::ArgRef, Box<Self>),
    Each(logic::Players, Box<Self>),
    AnyPlayer(logic::Players, Box<Self>),
    All(Vec<Self>),
    Any(Vec<Self>),
    Not(Box<Self>),
    True,
    InZone(terms::ZoneName, terms::ArgRef),
    /// The subject is the zone entity of the named zone (400.1).
    ZoneIs(terms::ZoneName),
    /// The object is in an owned zone (library, hand, graveyard, battlefield today) of one of the
    /// named players (400.1, 400.3). For shared zones (exile, stack) this is location only: the
    /// player set is not a zone-owner selector. “A card you own in exile” is
    /// `in_zone(EXILE) & owned_by(YOU)`.
    InZoneOf(terms::ZoneName, logic::Players),
    StepIs(logic::Step),
    /// 730.1: the game’s day-or-night designation is this one.
    DayNightIs(terms::DayNight),
    /// 712.8d/e: the subject’s up face is this face (“front face up” / “back face up”).
    FaceIs(terms::Face),
    StackEmpty,
    /// 702.62a: “you could begin to cast this card by putting it onto the stack” — the
    /// timing part of that test (117.1a, with a waived sorcery-timing restriction
    /// counting, as flash or “cast as though it had flash” waives it). Effects that
    /// would prohibit casting (702.62c) are judged separately by the suspend legality.
    CouldBeginToCast,
    ActivePlayer(terms::ArgRef),
    HasPriority(terms::ArgRef),
    ArgAmount(terms::ArgId, logic::Comparison),
    /// 717.1/701.52a/702.159a: the event's named amount argument is equal to a number
    /// lit up on the referenced object (“if the result is equal to a number that is lit
    /// up on this Attraction”).
    ArgLitUpOn(terms::ArgId, terms::ArgRef),
    /// The event's named argument is this kind of counter (702.63a, "last time counter").
    ArgCounter(terms::ArgId, terms::CounterId),
    ArgAtLeastRemainingToughness(terms::ArgId),
    Count(terms::ArgId, logic::Comparison),
    /// The number of objects matching the filter (a `logic::Filter`'s condition).
    CountOf(Box<Self>, logic::Comparison),
    CausedBy(terms::EventId),
    Happened(logic::EventPattern, terms::Window),
    LandPlayAvailable(terms::ArgRef),
    /// The event being checked is this event, and its holder (the argument) is the subject.
    EventIs(terms::EventId, terms::ArgRef),
    /// A named definition holds: its default holds, or a card says the subject counts as it.
    Defines(logic::DefinitionRef),
    /// Every object matching the filter is assigned an amount that satisfies the definition
    /// (CR 702.19b, “Once all those blocking creatures are assigned lethal damage”).
    EachAssigned(Box<logic::Filter>, logic::DefinitionRef),
    /// The subject's controller is this player argument (rule-side; 108.4).
    ControllerIs(terms::ArgRef),
    /// The activated ability (by arg id) is a mana ability (605.3a).
    ActivationIsManaAbility(terms::ArgId),
    /// The activated ability's timing restriction (602.5d / 307.5).
    ActivationTiming(terms::ArgId, terms::Timing),
    /// The activated ability's cost uses this permanent-activation symbol (107.5 / 107.6).
    ActivationPermanentKind(terms::ArgId, terms::PermanentActivation),
    /// The activated ability has this use limit (602.5b).
    ActivationLimitIs(terms::ArgId, terms::ActivationLimit),
    /// The activated ability was already activated in this window (602.5b).
    ActivationWasUsed(terms::ArgId, terms::Window),
    /// The subject was cast with the named alternative cost (CR 118.9, 702.34a), paid for the
    /// named instance of that keyword on it (702.152b).
    PaidAlternativeCost(terms::KeywordId, u32),
    /// The subject was cast paying the named additional cost at least once (CR 702.33d), for
    /// the named instance of that keyword on it (702.157b: each squad instance separately).
    /// `terms::ANY_INSTANCE` reads a payment to any instance (702.33d).
    PaidAdditionalCost(terms::KeywordId, u32),
    /// The named keyword instance's entering choice was made and put a nonzero number
    /// (CR 614.12a, recorded under the keyword id as paid costs are): tribute was paid
    /// (702.104b, read with `entering_choice(ID).was_made()`). The record is read on the
    /// permanent the entering object became (400.7). `terms::ANY_INSTANCE` reads a choice
    /// made under any instance.
    EnteringChoiceMade(terms::KeywordId, u32),
    /// The subject was cast from the named zone (601.2a: a spell is cast from where the
    /// card is; 702.127a: “cast from a graveyard”).
    CastFromZone(terms::ZoneName),
    /// The value announced for the named variable as the subject's spell was cast bears
    /// this comparison to it (CR 601.2b, 107.3m). Zero when no value was announced.
    ChosenVariable(terms::VariableName, logic::Comparison),
    /// 702.148a: text found within square brackets in a spell's rules text. The bracketed
    /// condition holds only while the spell's cleave cost was not paid; a spell cast for its
    /// cleave cost does not have the bracketed text while it is on the stack.
    Bracketed(Box<Self>),
    /// The subject's printed name is the given name (702.124i: “search their library for a
    /// card named [name]”).
    NameIs(terms::CardName),
    /// The subject's printed name is the name secretly chosen for the referenced object
    /// (702.106a–d: “Creatures you control with the chosen name”; the referencing ability is
    /// linked to the hidden agenda ability that chose the name, 607.2d).
    ChosenNameOf(terms::ArgRef),
    /// The subject's printed name is the same name as the referenced object's printed name
    /// (702.60a: “with the same name as this spell”).
    SameNameAs(terms::ArgRef),
    /// 607.2b: the event moved an object that this ability's own pair exiled: the object's
    /// `ExileLink` names this source and the checked ability's pair (`EventWithSource`). The word
    /// “this way” of a linked ability.
    ThisWay,
}

#[rustfmt::skip]
impl std::ops::Not for Condition {
    type Output = Self;
    fn not(self) -> Self { Self::Not(Box::new(self)) }
}

impl std::ops::BitAnd for Condition {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        let mut conjuncts = match self {
            Self::All(conjuncts) => conjuncts,
            single => vec![single],
        };
        match rhs {
            Self::All(others) => conjuncts.extend(others),
            single => conjuncts.push(single),
        }
        Self::All(conjuncts)
    }
}

impl std::ops::BitOr for Condition {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        let mut disjuncts = match self {
            Self::Any(disjuncts) => disjuncts,
            single => vec![single],
        };
        match rhs {
            Self::Any(others) => disjuncts.extend(others),
            single => disjuncts.push(single),
        }
        Self::Any(disjuncts)
    }
}

impl ToDatalog for Condition {
    type Output = Vec<Literal>;

    #[atomic_delegate(Condition, ToDatalog)]
    fn to_datalog(&self, scope: &mut Scope) -> Result<Self::Output, EngineError> {}
}

#[rustfmt::skip]
impl Condition {
    /// 612: “change its text” (702.96a, 702.148a) while this condition holds, as a
    /// text-changing ability of the spell.
    #[must_use]
    pub fn change_text(self, change: terms::TextChangeKind) -> terms::Modification { terms::Modification::TextChange(Box::new(terms::TextChange { when: self, change })) }
}

#[atomic_delegates]
impl Condition {
    #[must_use]
    pub fn bind<E: logic::event_args::EventArgs>(&self, event: &E) -> Self {}

    pub fn to_datalog_as(
        &self,
        scope: &mut Scope,
        subject: Term,
    ) -> Result<Vec<Literal>, EngineError> {
    }

    pub fn to_datalog_holds(&self, scope: &mut Scope, subject: Term) -> Result<Atom, EngineError> {}
}

impl Condition {
    /// This condition without "on the battlefield": a stated zone (109.2) or a died subject
    /// replaces the battlefield a type word carries instead of adding to it, and a bare
    /// `Has(OnBattlefield)` becomes `True`.
    #[must_use]
    pub fn without_battlefield(self) -> Self {
        let battlefield = Self::Has(logic::ComponentRef::of::<terms::OnBattlefield>());
        match self {
            Self::All(children) => {
                let kept: Vec<Self> =
                    children.into_iter().filter(|child| *child != battlefield).collect();
                if kept.is_empty() {
                    Self::True
                } else {
                    Self::All(kept)
                }
            }
            condition if condition == battlefield => Self::True,
            condition => condition,
        }
    }

    /// Whether this condition names a zone (109.2): “spell” names the stack
    /// (109.2b) and a stated zone replaces the battlefield a type word carries
    /// (109.2a). A group whose filter names no zone is searched on the
    /// battlefield.
    #[must_use]
    pub fn names_zone(&self) -> bool {
        match self {
            Self::Spell | Self::InZone(..) | Self::InZoneOf(..) => true,
            Self::All(children) | Self::Any(children) => children.iter().any(Self::names_zone),
            Self::Bracketed(inner) => inner.names_zone(),
            _ => false,
        }
    }

    /// 607.2b: whether this condition says “this way” (`this_way()`).
    #[must_use]
    pub fn has_this_way(&self) -> bool {
        match self {
            Self::ThisWay => true,
            Self::All(list) | Self::Any(list) => list.iter().any(Self::has_this_way),
            Self::Not(inner) | Self::Bracketed(inner) | Self::Of(_, inner) => inner.has_this_way(),
            Self::Defines(named) => (*(named.default)()).has_this_way(),
            _ => false,
        }
    }

    #[must_use]
    pub fn mentions_linked(
        &self,
        designation: terms::Designation,
        reference: terms::ArgRef,
    ) -> bool {
        match self {
            Self::LinkedTo(held, pointed) => *held == designation && *pointed == reference,
            Self::All(children) | Self::Any(children) => {
                children.iter().any(|child| child.mentions_linked(designation, reference))
            }
            Self::Not(inner)
            | Self::Bracketed(inner)
            | Self::Of(_, inner)
            | Self::CountOf(inner, _)
            | Self::Each(_, inner)
            | Self::AnyPlayer(_, inner) => inner.mentions_linked(designation, reference),
            Self::EachAssigned(filter, _) => filter.mentions_linked(designation, reference),
            _ => false,
        }
    }

    #[must_use]
    pub fn of(self, who: impl Into<terms::Subject>) -> Self {
        match who.into() {
            terms::Subject::One(reference) => Self::Of(reference, Box::new(self)),
            terms::Subject::Each(set) => Self::Each(set, Box::new(self)),
            terms::Subject::An(set) => Self::AnyPlayer(set, Box::new(self)),
        }
    }
}

#[atomic_delegates]
impl Condition {
    pub(crate) fn not_to_datalog(
        &self,
        scope: &mut Scope,
        subject: Term,
    ) -> Result<Vec<Literal>, EngineError> {
    }

    pub(crate) fn count_to_datalog(
        &self,
        scope: &mut Scope,
        subject: Term,
    ) -> Result<Vec<Literal>, EngineError> {
    }

    pub(crate) fn supported(&self, scope: &mut Scope, subject: Term) -> Option<Vec<Literal>> {}

    pub(crate) fn supported_active_player_of_controller(
        &self,
        scope: &mut Scope,
        subject: Term,
    ) -> Option<Vec<Literal>> {
    }

    pub(crate) fn supported_points_to_controller_of(
        &self,
        scope: &mut Scope,
        subject: Term,
    ) -> Option<Vec<Literal>> {
    }

    /// Replace `THIS` (the ability's source) with the event's own role.
    #[must_use]
    pub fn substitute_this(&self, subject: terms::ArgId) -> Self {}

    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}

    /// Push `Of(role, ..)` through `All`, `Any` and `Not`, so negation can reach each atom.
    #[must_use]
    pub(crate) fn distribute_of(&self) -> Self {}

    pub(crate) fn unsupported(&self) -> Result<Vec<Literal>, EngineError> {}
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::Condition;

    #[test]
    fn test_usage() {
        let tapped = card_text::has::<terms::Tapped>();
        assert_eq!(
            tapped,
            logic::Condition::Has(logic::ComponentRef::of::<terms::Tapped>())
        );
        let combined = tapped.clone() & Condition::True;
        assert_eq!(
            combined,
            Condition::All(vec![tapped.clone(), Condition::True])
        );
        let battlefield = card_text::has::<terms::OnBattlefield>();
        assert_eq!(battlefield.clone().without_battlefield(), Condition::True);
        assert_eq!(
            (battlefield & tapped.clone()).without_battlefield(),
            Condition::All(vec![tapped])
        );
        assert!(
            card_text::spell().names_zone(),
            "109.2b: “spell” names the stack"
        );
        assert!(
            card_text::creature().in_zone(crate::HAND.of(crate::YOU)).names_zone(),
            "109.2a: a stated zone names its zone"
        );
        assert!(
            !card_text::creature().names_zone(),
            "109.2: no zone named, battlefield"
        );
        assert!(!Condition::Not(Box::new(Condition::Spell)).names_zone());
        let assigned = logic::ObjectsGroup(logic::Filter::attacking()).is_assigned(ATTACK);
        assert_eq!(
            assigned,
            Condition::EachAssigned(
                Box::new(logic::Filter::attacking()),
                ATTACK.named().unwrap()
            )
        );
    }

    #[test]
    fn linked_to_mentions_its_designation_and_reference() {
        use crate::EXILED;
        use crate::THIS;
        use crate::card_text;
        use crate::terms;

        let haunted = card_text::permanent() & card_text::linked_to(EXILED, THIS);
        assert!(haunted.mentions_linked(EXILED, terms::ArgRef::from(THIS)));
        assert!(
            !haunted.mentions_linked(terms::Designation("test/other"), terms::ArgRef::from(THIS))
        );
        assert!(
            !card_text::linked_to(EXILED, THIS)
                .of(crate::YOU)
                .mentions_linked(EXILED, terms::arg_ref::YOU)
        );
        assert!(!Condition::True.mentions_linked(EXILED, terms::ArgRef::from(THIS)));
    }

    #[test]
    fn counter_arg_is_a_condition_on_the_event_argument() {
        let kind = terms::CounterId("122.1/time");
        assert_eq!(
            terms::ArgId("kind").is_counter(kind),
            Condition::ArgCounter(terms::ArgId("kind"), kind)
        );
    }
}
