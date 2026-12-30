use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::From;

/// A quantity an effect applies now (608.2h).
///
/// It can be fixed, read from an event argument, read from an object's characteristic, read as
/// the counters of a kind on an object, counted from objects matching a filter, or combined with
/// saturating arithmetic.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, serde::Serialize, serde::Deserialize)]
pub enum Amount {
    Fixed(u32),
    /// A fixed quantity a power/toughness change may state negatively (“−1/−1”);
    /// read as a plain quantity it counts as zero (107.1b), and only the
    /// power/toughness performer reads the sign.
    #[from(ignore)]
    SignedFixed(i32),
    FromArg(terms::ArgId),
    Characteristic(terms::CharacteristicOf),
    /// The power of the creature tapped to pay this ability's tap-others cost, read as the
    /// ability resolves (608.2h), with last known information if it has left the battlefield
    /// (113.7a). 702.184a station: “Put a number of charge counters on this permanent equal
    /// to the tapped creature’s power.” A negative power counts as zero. When several
    /// creatures were tapped their clamped powers are summed; station taps exactly one.
    TappedCreaturePower,
    /// The number of counters of one kind on an object, read when the effect resolves.
    ///
    /// 608.2h If an effect requires information from the game (such as the number of creatures on
    /// the battlefield), the answer is determined only once, when the effect is applied. If the
    /// effect requires information from a specific object, including the source of the ability
    /// itself, the effect uses the current information of that object if it’s in the public zone it
    /// was expected to be in; if it’s no longer in that zone, or if the effect has moved it from a
    /// public zone to a hidden zone, the effect uses the object’s last known information. See rule
    /// 113.7a. If an ability states that an object does something, it’s the object as it exists—or
    /// as it most recently existed—that does it, not the ability.
    Counters {
        kind: terms::CounterId,
        of: terms::ArgRef,
    },
    /// “gain life equal to the number of cards in your hand”: a player quantity of one
    /// player, read when the effect resolves.
    ///
    /// 608.2h If an effect requires information from the game (such as the number of creatures on
    /// the battlefield), the answer is determined only once, when the effect is applied.
    ///
    /// 107.1b: “If a calculation that would determine the result of an effect yields a negative
    /// number, zero is used instead, unless that effect doubles, triples, or sets to a specific
    /// value a player’s life total or the power and/or toughness of a creature or creature card.”
    ///
    /// A subject naming several players (`each`/`an`) has no amount meaning: no printed wording
    /// uses one as an amount, so it reads as zero rather than inventing a sum or a choice.
    #[from(ignore)]
    OfPlayer(terms::PlayerQuantityOf),
    /// The number of objects matching the filter, counted when the effect resolves.
    Count(Box<logic::Filter>),
    /// The quantity minus another quantity, never below zero (107.1b).
    Minus(Box<Self>, Box<Self>),
    /// A keyword amount multiplied by another quantity.
    Times(terms::KeywordAmount, Box<Self>),
    /// How many times the named additional cost was paid for this object (702.157a squad:
    /// “create a token … for each time its squad cost was paid”).
    PaidAdditionalCost {
        id: terms::KeywordId,
        /// The keyword instance whose payments are counted (702.157b);
        /// `terms::ANY_INSTANCE` counts every instance (702.33d).
        instance: u32,
        of: terms::ArgRef,
    },
    /// "how many" past events matched (608.2h), counted when the effect is applied; with `before`,
    /// only those that happened before the object `before` names was cast (702.40a storm).
    HappenedCount {
        pattern: logic::EventPattern,
        window: terms::Window,
        before: Option<terms::ArgRef>,
    },
    /// Sunburst: the entering counters, one for each color of mana spent to cast the object.
    /// The count is the entering object's `ColorsOfManaSpent` record (601.2h), read when the
    /// move is replaced (614.1c); the 614 pipeline turns it into `Fixed` before the move performs.
    ColorsOfManaSpent,
    /// “for each … this way” (702.38a amplify, 702.82a devour): the number the entering choice
    /// (614.12a) chose, read when the choice is answered. The 614 pipeline turns it into `Fixed`
    /// before the move performs, like `ColorsOfManaSpent`.
    ChosenAsEntersCount,
    /// The number recorded for the entering choice made under the named keyword id and
    /// instance (702.82b “the number of creatures it devoured”, read with
    /// `entering_choice(ID).count()`): the record is written on the entering object when
    /// the choice is answered and read on the permanent it becomes (400.7), as paid
    /// additional costs are (702.33d). Zero when no such choice was made.
    #[from(ignore)]
    EnteringChoiceCount {
        id: terms::KeywordId,
        instance: u32,
        of: terms::ArgRef,
    },
    /// The value announced for the named variable as the spell that became the entering
    /// permanent was cast (107.3a, 107.3m). Zero when no value was announced, as for a
    /// permanent put onto the battlefield without being cast (107.3m: “although the value
    /// of X for that permanent is 0”). The 614 pipeline turns it into `Fixed` when the move
    /// is replaced (614.1c), like `ColorsOfManaSpent`; only X is recorded on the spell
    /// today, so Y and Z resolve to 0, as `Condition::ChosenVariable` answers them.
    ChosenVariable(terms::VariableName),
    /// For each Phyrexian mana symbol in the entering spell's cost paid with life
    /// (601.2b, 107.4f: “either with one mana of its color or by paying 2 life”).
    /// The count is the entering object's `PhyrexianLifePaid` record, read when the
    /// move is replaced (614.1c); zero when the object was not cast. The 614 pipeline
    /// turns it into `Fixed` before the move performs, like `ColorsOfManaSpent`.
    PhyrexianLifePaid,
    /// The total life lost by the effect before this one (702.101a extort: “you gain life
    /// equal to the total life lost this way”): the 119.3 performer applies the follow-up
    /// after the losses it followed are lost and puts their total on the follow-up's
    /// context, so a player a card kept from losing life (119.8) contributes nothing.
    /// Read through `logic::LifeLost::total` in a `then` follow-up.
    LifeLostByPreviousEffect,
    /// “That many” counters of one kind the permanent would enter with (702.150a:
    /// “with one or more loyalty counters on it”). The count is the sum of the
    /// entering counters of that kind already on the move when this replacement is
    /// taken (614.12); the 614 pipeline turns it into `Fixed` then, like
    /// `ColorsOfManaSpent`, and leaves it unresolved when an entering amount of
    /// that kind is not yet `Fixed`.
    EnteringCounters(terms::CounterId),
}

#[atomic_delegates]
impl Amount {
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}
}

impl From<terms::KeywordAmount> for Amount {
    fn from(amount: terms::KeywordAmount) -> Self {
        Self::Fixed(u32::try_from(*amount).unwrap_or_default())
    }
}

impl From<i32> for Amount {
    fn from(amount: i32) -> Self {
        Self::Fixed(u32::try_from(amount).unwrap_or_default())
    }
}

impl From<terms::Count> for Amount {
    fn from(count: terms::Count) -> Self {
        match count {
            terms::Count::Arg(id) => Self::FromArg(id),
            terms::Count::Matching(filter) => Self::Count(Box::new(filter)),
        }
    }
}

/// The quantity minus a fixed number, never below zero (107.1b).
#[rustfmt::skip]
impl std::ops::Sub<u32> for Amount {
    type Output = Self;

    fn sub(self, rhs: u32) -> Self::Output { Self::Minus(Box::new(self), Box::new(Self::Fixed(rhs))) }
}

/// The quantity minus another quantity, never below zero (107.1b).
#[rustfmt::skip]
impl std::ops::Sub<Self> for Amount {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output { Self::Minus(Box::new(self), Box::new(rhs)) }
}

#[rustfmt::skip]
impl std::ops::Sub<u32> for terms::Count {
    type Output = Amount;

    fn sub(self, rhs: u32) -> Self::Output { Amount::from(self) - rhs }
}

#[rustfmt::skip]
impl std::ops::Mul<terms::Amount> for terms::KeywordAmount {
    type Output = Amount;

    fn mul(self, rhs: terms::Amount) -> Self::Output { Amount::Times(self, Box::new(rhs)) }
}

/// `N * amount` as written in a keyword (702.38a amplify: “enters with N +1/+1 counters …
/// for each card revealed”): the keyword's N times another quantity. A negative N counts
/// as zero when the amount resolves (107.1b), as with `Amount::from(i32)`.
#[rustfmt::skip]
impl std::ops::Mul<terms::Amount> for i32 {
    type Output = Amount;

    fn mul(self, rhs: terms::Amount) -> Self::Output {
        Amount::Times(terms::KeywordAmount(self), Box::new(rhs))
    }
}

/// `N * count(..)`: the keyword's N times a counted quantity (702.23a rampage).
#[rustfmt::skip]
impl std::ops::Mul<terms::Count> for i32 {
    type Output = Amount;

    fn mul(self, rhs: terms::Count) -> Self::Output {
        Amount::Times(terms::KeywordAmount(self), Box::new(Amount::from(rhs)))
    }
}
