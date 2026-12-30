use crate::terms;

/// A cost that taps other creatures the activator controls (118.12: the player carries out the
/// instructions in the cost; 702.122a, 702.171a, 702.184a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TapOthers {
    /// “Tap any number of other untapped creatures you control with total power N or greater”
    /// (702.122a crew, 702.171a saddle).
    TotalPower(terms::TotalPower),
    /// “Tap another untapped creature you control” (702.184a station): exactly one creature,
    /// of any power.
    OneOther,
}

#[cfg(test)]
mod tests {
    use super::TapOthers;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(
            TapOthers::TotalPower(terms::TotalPower(3)),
            TapOthers::TotalPower(terms::TotalPower(3))
        );
        assert_ne!(
            TapOthers::OneOther,
            TapOthers::TotalPower(terms::TotalPower(0))
        );
    }
}
