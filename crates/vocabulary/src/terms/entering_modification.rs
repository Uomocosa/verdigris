use crate::terms;

/// 614.1c/d. What a replacement changes about how a permanent enters.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnteringModification {
    /// 614.1c “enters tapped” (110.5b is the untapped default).
    EntersTapped,
    /// 614.1c/122.6 “enters with N counters”.
    EntersWithCounters(terms::CounterAmount),
}

// no test_usage necessary
