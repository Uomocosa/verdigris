use crate::logic;
use crate::terms;

/// The result of an effect that created objects: the objects it put onto the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Created;

#[rustfmt::skip]
impl Created {
    /// The created objects as a reference a following effect can name.
    #[must_use]
    pub const fn tokens(&self) -> terms::ArgRef { terms::ArgRef::Created }

    /// 702.101a: “the total life lost this way” by the effect this follows, for a follow-up
    /// that gains that much life itself.
    #[must_use]
    pub const fn total(&self) -> terms::Amount { terms::Amount::LifeLostByPreviousEffect }

    /// The created objects gain the ability (611.2a).
    pub fn gain(self, ability: impl Into<logic::Ability>) -> logic::Lasting {
        self.tokens().gain(ability)
    }
}

/// 400.7j: a following part of the effect finds the object the effect moved, so the created
/// objects are named by the bare value.
#[rustfmt::skip]
impl From<Created> for terms::ArgRef {
    fn from(_: Created) -> Self { Self::Created }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(logic::Created.tokens(), terms::ArgRef::Created);
        assert_eq!(
            logic::Created.total(),
            terms::Amount::LifeLostByPreviousEffect
        );
    }
}
