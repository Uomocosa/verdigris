use crate::terms;

/// The cards a player revealed for an entering choice (702.38a), as the follow-up's count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Revealed;

#[rustfmt::skip]
impl Revealed {
    /// The number of cards revealed, read when the choice is answered (614.12a).
    #[must_use]
    pub const fn count(self) -> terms::Amount {
        terms::Amount::RevealedCount
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::Revealed;

    #[test]
    fn test_usage() {
        assert_eq!(Revealed.count(), terms::Amount::RevealedCount);
    }
}
