use crate::logic;
use crate::terms;

/// 614.1c/d. What a replacement changes about how a permanent enters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnteringModification {
    /// “enters tapped” (110.5b is the untapped default).
    EntersTapped,
    /// 712.13/712.14a: the permanent enters with this printed face up instead of the default
    /// (the stack face for a resolving spell, the front face from any other zone).
    EntersFace(terms::Face),
    /// 614.1c/122.6 “enters with N counters”.
    EntersWithCounters(terms::CounterAmount),
    /// 702.82a/c “As this object enters, you may sacrifice any number of [quality]. This permanent
    /// enters with N +1/+1 counters on it for each permanent sacrificed this way.” 614.12a: the
    /// choice is made before the permanent enters; the sacrificed permanents leave as part of it.
    Devour {
        per: terms::KeywordAmount,
        quality: Box<logic::Filter>,
    },
    /// “As this object enters, reveal any number of cards from your hand that share a
    /// creature type with it. This permanent enters with N +1/+1 counters on it for each card
    /// revealed this way. You can’t reveal this card or any other cards that are entering the
    /// battlefield at the same time as this card.”
    ///
    /// The choice is made before the permanent enters (614.12a).
    Amplify { per: terms::KeywordAmount },
    /// “As this creature enters, choose an opponent. That player may put an additional
    /// N +1/+1 counters on it as it enters.”
    ///
    /// Both choices are made before it enters (614.12a).
    Tribute { amount: terms::KeywordAmount },
    /// 702.155b/714.3a: as this Saga enters, its controller chooses a number from one to its
    /// final chapter number; it enters with that many lore counters. The choice is made before
    /// it enters (614.12a).
    ReadAhead,
    /// Sunburst: the counter kind follows the printed type line and the count follows the
    /// spell's spent-colour record, both read when the move is replaced (614.1c), so
    /// `modified` leaves the move unchanged and the 614 pipeline resolves this variant
    /// first, like devour.
    Sunburst,
    /// Ravenous (702.156a): the count is the value of X announced as the spell was cast
    /// (601.2b, 107.3m), read when the move is replaced (614.1c), so `modified` leaves the
    /// move unchanged and the 614 pipeline resolves this variant first, like devour.
    Ravenous,
    /// Compleated (702.150a): the count to take off is two for each Phyrexian mana symbol
    /// the caster chose to pay with life (601.2b, 107.4f), recorded on the spell when its
    /// cost was paid and read back when the move is replaced (614.1c), so `modified`
    /// leaves the move unchanged and the 614 pipeline resolves this variant itself.
    Compleated,
    /// 614.12a: a modification the entering permanent's controller may choose before it enters.
    Optional {
        modification: Box<Self>,
        /// "If you don't, ...": a follow-up on the new object (400.7j, 611.2e).
        otherwise: Option<Box<logic::Effect>>,
    },
    /// The declined branch, expanded by the pipeline; `otherwise` follows the move (400.7j).
    Declined(Option<Box<logic::Effect>>),
}

// no test_usage necessary
