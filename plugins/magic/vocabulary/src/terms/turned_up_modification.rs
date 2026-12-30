use crate::terms;

/// 708.11/614.1e. Applied while being turned face up, not afterward.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TurnedUpModification {
    /// “put N counters on it” (702.37b megamorph's one +1/+1 counter; Bubble Smuggler's four).
    PutCounters(terms::CounterAmount),
}

#[cfg(test)]
mod tests {
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::terms;

    use super::TurnedUpModification;

    #[test]
    fn test_usage() {
        let modification = TurnedUpModification::PutCounters(1 * PLUS_ONE_PLUS_ONE);
        assert_eq!(
            modification,
            TurnedUpModification::PutCounters(terms::CounterAmount {
                count: terms::Amount::Fixed(1),
                kind: PLUS_ONE_PLUS_ONE,
            })
        );
    }
}
