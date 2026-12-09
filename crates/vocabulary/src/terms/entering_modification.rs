use crate::logic;
use crate::terms;

/// 614.1c/d. What a replacement changes about how a permanent enters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnteringModification {
    /// 614.1c “enters tapped” (110.5b is the untapped default).
    EntersTapped,
    /// 614.1c/122.6 “enters with N counters”.
    EntersWithCounters(terms::CounterAmount),
    /// 614.12a: a modification the entering permanent's controller may choose before it enters.
    Optional {
        modification: Box<Self>,
        /// 702.136a "If you don't, ...": a follow-up on the new object (400.7j, 611.2e).
        otherwise: Option<Box<logic::Effect>>,
    },
    /// The declined branch, expanded by the pipeline; `otherwise` follows the move (400.7j).
    Declined(Option<Box<logic::Effect>>),
}

// no test_usage necessary
