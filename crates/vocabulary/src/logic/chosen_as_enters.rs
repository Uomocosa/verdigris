use crate::terms;

/// The number an entering choice chose (702.38a reveal, 702.82a sacrifice, 702.155b choose a
/// number), as the follow-up's count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChosenAsEnters;

#[rustfmt::skip]
impl ChosenAsEnters {
    /// The number chosen, read when the choice is answered (614.12a).
    #[must_use]
    pub const fn count(self) -> terms::Amount {
        terms::Amount::ChosenAsEntersCount
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::ChosenAsEnters;

    #[test]
    fn test_usage() {
        assert_eq!(ChosenAsEnters.count(), terms::Amount::ChosenAsEntersCount);
    }
}
