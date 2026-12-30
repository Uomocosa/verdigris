use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// 614.1c/d. What a replacement changes about how a permanent enters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum EnteringModification {
    /// “enters tapped” (110.5b is the untapped default).
    EntersTapped,
    /// 712.13/712.14a: the permanent enters with this printed face up instead of the default
    /// (the stack face for a resolving spell, the front face from any other zone).
    EntersFace(terms::Face),
    /// 614.1c/122.6 “enters with N counters”.
    EntersWithCounters(terms::CounterAmount),
    /// 614.1c/122.6 instead-enters-with-counters: the entering counters of the
    /// amount's kind are replaced by the amount (zero removes them), not added
    /// to. The 614 pipeline resolves the amount to `Fixed` when the move is
    /// replaced; an unresolved amount leaves the move unchanged.
    InsteadEntersWithCounters(Box<terms::CounterAmount>),
    /// 614.12a: as the permanent enters, its controller makes `choice` (702.38a reveal, 702.82a/c
    /// sacrifice, 702.104a choose an opponent, 702.155b choose a number); `then` is the follow-up
    /// that reads the number chosen (`Amount::ChosenAsEntersCount`) once it is answered. The
    /// chosen permanents leave as part of a sacrifice choice.
    ///
    /// The number chosen is recorded under the keyword instance that supplies this
    /// modification (`record_id`/`record_instance`, stamped by
    /// `Keyword::abilities_with_instance`), as paid costs are recorded under their keyword
    /// (702.33d): a later ability reads it back with `entering_choice(ID)` (702.82b “it
    /// devoured”, 702.104b “if tribute wasn’t paid”), following the permanent that enters
    /// (400.7). `record_id` is `None` until the enclosing keyword stamps it.
    AsEnters {
        choice: Box<terms::EnteringChoice>,
        then: Box<Self>,
        record_id: Option<terms::KeywordId>,
        record_instance: u32,
    },
    /// 614.12a: a modification the entering permanent's controller may choose before it enters.
    Optional {
        modification: Box<Self>,
        /// "If you don't, ...": a follow-up on the new object (400.7j, 611.2e).
        otherwise: Option<Box<logic::Effect>>,
    },
    /// Only `effect` on the new object after the move (400.7j), with no other
    /// modification: dash, blitz and warp create their delayed triggered ability as the
    /// permanent enters (702.109a, 702.152a, 702.185a; 603.7a), so nothing goes on the
    /// stack at that time.
    FollowUp(Box<logic::Effect>),
    /// The declined branch, expanded by the pipeline; `otherwise` follows the move (400.7j).
    Declined(Option<Box<logic::Effect>>),
}

#[atomic_delegates]
impl EnteringModification {
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}
}

// no test_usage necessary
