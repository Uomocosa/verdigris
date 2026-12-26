use crate::terms;
use atomic_delegate_macros::atomic_delegates;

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

#[atomic_delegates]
impl ChosenAsEnters {
    /// 702.104a: “that player may put … on it as it enters”: the entering counters are
    /// scaled by the number the chosen player chose (1 if they put them on it, 0 if not).
    #[must_use]
    pub fn may_have(self, replacement: terms::Replacement) -> terms::Replacement {}
}

#[cfg(test)]
mod tests {
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::card_text;
    use crate::terms;

    use super::ChosenAsEnters;

    #[test]
    fn test_usage() {
        let chosen = ChosenAsEnters;
        assert_eq!(chosen.count(), terms::Amount::ChosenAsEntersCount);
        assert_eq!(
            chosen.may_have(card_text::enters_with(3 * PLUS_ONE_PLUS_ONE)),
            card_text::enters_with(3 * chosen.count() * PLUS_ONE_PLUS_ONE),
        );
    }
}
